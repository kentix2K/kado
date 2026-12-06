//! Kado : interface Slint. Toute la logique métier est dans `kado-core`.
use std::cell::{OnceCell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};

use kado_core::cards::{Card, Course, DECKS, Deck};
use kado_core::check::{self, Verdict};
use kado_core::romaji::Romanizer;
use kado_core::srs::{self, Daily, Dir, KNOWN_BOX, Progress, Rng, Session, Settings, Unit};
use kado_core::store;
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

slint::include_modules!();

const PARTICLES: [&str; 12] = [
    "は", "が", "を", "に", "へ", "で", "と", "も", "の", "から", "まで", "より",
];

fn model<T: Clone + 'static>(v: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(v))
}

/// Sur iPhone : `Library/Application Support/kado` du bac à sable. Sur PC : `KADO_DATA`.
fn data_dir() -> PathBuf {
    let dir = if cfg!(target_os = "ios") {
        PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
            .join("Library/Application Support/kado")
    } else {
        std::env::var_os("KADO_DATA").map_or_else(|| PathBuf::from("test-data"), PathBuf::from)
    };
    let _ = std::fs::create_dir_all(&dir);
    dir
}

fn now() -> std::time::Duration {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
}

/// Jour local, en jours depuis 1970.
fn today() -> i64 {
    #[cfg(target_os = "ios")]
    let offset = objc2_foundation::NSTimeZone::localTimeZone().secondsFromGMT() as i64;
    #[cfg(not(target_os = "ios"))]
    let offset = 0;
    (now().as_secs() as i64 + offset).div_euclid(86_400)
}

struct App {
    ui: slint::Weak<AppWindow>,
    course: Course,
    index: check::Index,
    /// Synonymes du DLC 1, construits à la première réponse qui en a besoin.
    dlc_index: OnceCell<check::Index>,
    romanizer: Romanizer,
    settings: Settings,
    progress: Progress,
    daily: Daily,
    path: PathBuf,
    save_error: String,
    rng: Rng,
    session: Option<Session>,
    generation: i32,
    /// Particules posées dans les trous de la carte courante.
    holes: Vec<String>,
    answered: bool,
}

impl App {
    fn save(&mut self) {
        self.save_error = match store::save(&self.path, &self.settings, &self.progress, &self.daily)
        {
            Ok(()) => String::new(),
            Err(e) => format!("Sauvegarde impossible : {e}"),
        };
    }

    fn change(&mut self, f: impl FnOnce(&mut Settings)) {
        f(&mut self.settings);
        self.save();
        self.show_home();
    }

    // ---------------------------------------------------------------- accueil

    fn show_home(&mut self) {
        let Some(ui) = self.ui.upgrade() else { return };
        let home = ui.global::<Home>();
        let day = today();
        // Nouveau jour, ou aucun mot tiré (paquets vides) : on tire les mots du jour.
        if self.daily.day != day || self.daily.ids.is_empty() {
            self.daily = Daily::pick(&self.course, &self.settings, &self.progress, day);
            self.save();
        }
        let (learned, total) = self
            .daily
            .count(&self.course, &self.settings, &self.progress);
        home.set_daily_learned(learned as i32);
        home.set_daily_total(total as i32);
        let (mut due, mut fresh, mut known) = (0, 0, 0);
        let units = self.settings.units(&self.course);
        for u in &units {
            match self
                .progress
                .get(&srs::key(&self.course.cards[u.card], u.dir))
            {
                None => fresh += 1,
                Some(s) => {
                    due += i32::from(s.due <= day);
                    known += i32::from(s.level >= KNOWN_BOX);
                }
            }
        }
        home.set_due(due);
        home.set_fresh(fresh);
        home.set_known(known);
        home.set_available(units.len() as i32);
        let decks = DECKS.iter().map(|&(deck, name)| DeckItem {
            name: name.into(),
            count: self.course.cards.iter().filter(|c| c.deck == deck).count() as i32,
            on: self.settings.decks[deck.index()],
        });
        home.set_decks(model(decks.collect()));
        let lessons = self.course.lessons.iter().map(|l| {
            let (mut total, mut seen, mut known) = (0u32, 0u32, 0u32);
            for c in &self.course.cards {
                if !self.settings.decks[c.deck.index()] || !c.lessons.contains(&l.no) {
                    continue;
                }
                for &d in self.settings.dirs(c.deck) {
                    total += 1;
                    if let Some(s) = self.progress.get(&srs::key(c, d)) {
                        seen += 1;
                        known += u32::from(s.level >= KNOWN_BOX);
                    }
                }
            }
            LessonItem {
                label: l.label.as_str().into(),
                title: l.title.as_str().into(),
                on: self.settings.lessons.contains(&l.no),
                seen: seen as f32 / total.max(1) as f32,
                known: known as f32 / total.max(1) as f32,
            }
        });
        home.set_lessons(model(lessons.collect()));
        home.set_dir(self.settings.dir);
        home.set_write(self.settings.write);
        home.set_length(self.settings.length as i32);
        home.set_shuffle(self.settings.shuffle);
        home.set_romaji(self.settings.romaji);
        home.set_error(self.save_error.as_str().into());
    }

    fn go_home(&mut self) {
        self.session = None;
        self.show_home();
        if let Some(ui) = self.ui.upgrade() {
            ui.set_screen(0);
        }
    }

    fn start(&mut self, units: Option<Vec<Unit>>) {
        let units = units.unwrap_or_else(|| {
            srs::compose(
                &self.course,
                &self.settings,
                &self.progress,
                today(),
                &mut self.rng,
            )
        });
        if units.is_empty() {
            self.go_home();
            return;
        }
        self.session = Some(Session::new(units));
        self.show_card();
    }

    // ------------------------------------------------------------------ carte

    fn current(&self) -> Option<(Unit, &Card)> {
        let u = self.session.as_ref()?.current()?;
        Some((u, &self.course.cards[u.card]))
    }

    /// 0 écrire, 1 retourner, 2 particules.
    fn kind(&self, u: Unit, c: &Card) -> i32 {
        if !self.settings.write
            || (c.deck == Deck::S && u.dir == Dir::K)
            || (c.deck.is_script() && u.dir == Dir::F)
        {
            1
        } else if c.deck == Deck::P {
            2
        } else {
            0
        }
    }

    fn show_card(&mut self) {
        let Some(ui) = self.ui.upgrade() else { return };
        self.answered = false;
        let Some((u, c)) = self.current() else {
            self.show_summary();
            return;
        };
        let kind = self.kind(u, c);
        let study = ui.global::<Study>();
        let to_kana = u.dir == Dir::F;
        let lesson = c.lessons.first().and_then(|n| self.course.lesson(*n));
        let retry = self.session.as_ref().is_some_and(Session::is_retry);
        study.set_tag(
            format!(
                "{}{}{}",
                lesson.map_or(String::new(), |l| format!("Leçon {} · ", l.label)),
                c.deck.label(),
                if retry { " · encore une fois" } else { "" }
            )
            .into(),
        );
        study.set_prompt(
            match (c.deck, u.dir) {
                (Deck::P, _) => "Complète avec les particules",
                (Deck::C, _) => "Conjugue",
                (Deck::H | Deck::T | Deck::J, Dir::F) => "Trace-le de mémoire",
                (Deck::H | Deck::T, Dir::K) => "Écris la lecture en rōmaji",
                (Deck::J, Dir::K) => "Donne un sens en français",
                (_, Dir::F) => "Écris en kana",
                (_, Dir::K) => "Traduis en français",
            }
            .into(),
        );
        let question = if to_kana { &c.fr } else { &c.kana };
        study.set_question(question.as_str().into());
        study.set_question_size(text_size(question));
        // Au dos d'une carte conjugaison la forme demandée reste affichée.
        study.set_detail(match c.deck {
            Deck::C => format!("{}\n{}", c.form, c.base).into(),
            Deck::J => c.form.as_str().into(),
            // Le rōmaji seul ne distingue pas じ de ぢ.
            Deck::H | Deck::T if to_kana && !c.note.is_empty() => {
                format!("{} · série du d", c.form).into()
            }
            Deck::H | Deck::T => c.form.as_str().into(),
            // Beaucoup d'homophones : le kanji dit duquel il s'agit.
            Deck::D if !to_kana => c.kanji.as_str().into(),
            Deck::P if kind == 1 => c.kana.as_str().into(),
            _ => SharedString::new(),
        });
        study.set_kind(kind);
        study.set_to_kana(to_kana);
        study.set_placeholder(
            match (to_kana, c.deck.is_kana()) {
                (true, _) => "rōmaji ou kana",
                (_, true) => "en rōmaji",
                _ => "en français",
            }
            .into(),
        );
        study.set_preview(SharedString::new());
        study.set_answered(false);
        study.set_given(SharedString::new());
        let holes = vec![String::new(); c.answers.len()];
        if let Some(s) = &self.session {
            study.set_progress(s.done as f32 / s.total.max(1) as f32);
            let n = (s.done + usize::from(!retry)).min(s.total);
            study.set_counter(format!("{n} / {}", s.total).into());
        }
        self.holes = holes;
        self.show_holes(None);
        self.generation += 1;
        study.set_generation(self.generation);
        ui.set_screen(1);
    }

    /// Découpe la phrase à trous en lignes de largeur connue.
    fn show_holes(&self, per: Option<&[bool]>) {
        const CHAR: f32 = 25.0;
        const MAX: f32 = 300.0;
        let (Some(ui), Some((_, c))) = (self.ui.upgrade(), self.current()) else {
            return;
        };
        let study = ui.global::<Study>();
        if c.deck != Deck::P {
            study.set_rows(model(vec![]));
            return;
        }
        let active = self.holes.iter().position(String::is_empty);
        let mut rows: Vec<Vec<Seg>> = vec![vec![]];
        let mut used = 0.0;
        let mut hole = 0usize;
        for ch in c.kana.chars() {
            let is_hole = ch == '＿';
            let w = if is_hole { 56.0 } else { CHAR };
            // Une ponctuation ne commence jamais une ligne.
            if used + w > MAX && !"。、".contains(ch) {
                rows.push(vec![]);
                used = 0.0;
            }
            used += w + 2.0;
            let mut seg = Seg {
                text: ch.to_string().into(),
                hole: -1,
                state: 0,
                active: false,
                width: w,
            };
            if is_hole {
                seg.text = self.holes.get(hole).map_or("", String::as_str).into();
                seg.hole = hole as i32;
                seg.active = per.is_none() && active == Some(hole);
                seg.state = per
                    .and_then(|p| p.get(hole))
                    .map_or(0, |ok| if *ok { 1 } else { 2 });
                hole += 1;
            }
            if let Some(row) = rows.last_mut() {
                row.push(seg);
            }
        }
        let rows = rows.into_iter().map(|r| SegRow { segs: model(r) });
        study.set_rows(model(rows.collect()));
        study.set_can_check(active.is_none());
    }

    fn particle(&mut self, i: i32) {
        if self.answered {
            return;
        }
        let p = PARTICLES.get(i as usize).copied().unwrap_or_default();
        if let Some(h) = self.holes.iter_mut().find(|h| h.is_empty()) {
            *h = p.to_string();
        }
        self.show_holes(None);
    }

    fn clear_hole(&mut self, i: i32) {
        if let Some(h) = self.holes.get_mut(i as usize) {
            h.clear();
        }
        self.show_holes(None);
    }

    fn check(&mut self, text: &str) {
        if self.answered {
            return;
        }
        let Some((u, c)) = self.current() else { return };
        if self.kind(u, c) == 2 {
            if self.holes.iter().any(String::is_empty) {
                return;
            }
            let per = check::check_particles(c, &self.holes);
            let ok = per.iter().all(|x| *x);
            self.show_holes(Some(&per));
            self.answer(if ok { Verdict::Right } else { Verdict::Wrong }, "");
            return;
        }
        if text.trim().is_empty() {
            return;
        }
        let index = if c.deck == Deck::D {
            self.dlc_index
                .get_or_init(|| check::Index::new(&self.course.cards, Deck::D))
        } else {
            &self.index
        };
        let (verdict, given) = match u.dir {
            Dir::K if c.deck.is_kana() => (check::check_reading(c, text), text.trim().to_string()),
            Dir::F => (
                check::check_kana(c, text, index),
                check::romaji_to_hira(text.trim()),
            ),
            Dir::K => (check::check_fr(c, text, index), text.trim().to_string()),
        };
        self.answer(verdict, &given);
    }

    fn dont_know(&mut self) {
        if self.answered {
            return;
        }
        if let Some((u, c)) = self.current()
            && self.kind(u, c) == 2
        {
            let per = check::check_particles(c, &self.holes);
            self.show_holes(Some(&per));
        }
        self.answer(Verdict::Wrong, "");
    }

    fn answer(&mut self, verdict: Verdict, given: &str) {
        self.record(verdict != Verdict::Wrong);
        self.show_back(
            match verdict {
                Verdict::Wrong => 0,
                Verdict::Right => 1,
                Verdict::Other => 2,
            },
            given,
        );
    }

    fn record(&mut self, ok: bool) {
        if let Some(s) = &mut self.session {
            s.answer(&self.course, &mut self.progress, ok, today());
        }
        self.save();
    }

    fn show_back(&mut self, verdict: i32, given: &str) {
        self.answered = true;
        let (Some(ui), Some((u, c))) = (self.ui.upgrade(), self.current()) else {
            return;
        };
        let study = ui.global::<Study>();
        let answer = match u.dir {
            Dir::F => c.japanese().replace('／', " ／ "),
            Dir::K => c.fr.clone(),
        };
        study.set_answer_size(text_size(&answer));
        study.set_answer(answer.into());
        let romaji = if self.settings.romaji && !c.deck.is_script() {
            let verb = (c.deck == Deck::C && c.form.contains("dictionnaire"))
                || (c.deck == Deck::D && c.form == "v");
            self.romanizer.romaji(c.japanese(), verb)
        } else {
            String::new()
        };
        study.set_romaji(romaji.into());
        study.set_kanji(c.kanji.as_str().into());
        study.set_note(c.note.as_str().into());
        study.set_given(given.into());
        study.set_verdict(verdict);
        if let Some(s) = &self.session {
            study.set_progress(s.done as f32 / s.total.max(1) as f32);
        }
        study.set_answered(true);
    }

    fn grade(&mut self, ok: bool) {
        if self.answered {
            self.record(ok);
            self.next();
        }
    }

    fn was_right(&mut self) {
        if let Some(s) = &mut self.session {
            s.override_right(&self.course, &mut self.progress, today());
        }
        self.save();
        self.next();
    }

    fn next(&mut self) {
        if !self.answered {
            return;
        }
        if let Some(s) = &mut self.session {
            s.next();
        }
        self.show_card();
    }

    // ------------------------------------------------------------------ bilan

    fn show_summary(&mut self) {
        let (Some(ui), Some(s)) = (self.ui.upgrade(), &self.session) else {
            return;
        };
        let summary = ui.global::<Summary>();
        let ratio = s.right as f32 / s.total.max(1) as f32;
        summary.set_score(format!("{} / {}", s.right, s.total).into());
        summary.set_phrase(
            match ratio {
                r if r >= 1.0 => "Sans faute ! よくできました",
                r if r >= 0.8 => "Très bien, ça rentre.",
                r if r >= 0.5 => "Bon début, on continue.",
                _ => "Ça viendra en répétant.",
            }
            .into(),
        );
        summary.set_arc(arc(ratio).into());
        let missed = s.missed.iter().map(|u| {
            let c = &self.course.cards[u.card];
            let fr = if c.deck != Deck::C {
                c.fr.clone()
            } else {
                format!("{} ({})", c.fr, c.form)
            };
            MissedItem {
                fr: fr.into(),
                ja: c.japanese().into(),
            }
        });
        summary.set_missed(model(missed.collect()));
        ui.set_screen(2);
    }

    fn redo(&mut self) {
        let missed = self.session.take().map(|s| s.missed).unwrap_or_default();
        self.start(Some(missed));
    }
}

fn text_size(s: &str) -> f32 {
    if s.chars().count() <= 2 && s.chars().all(|c| c > '\u{3000}') {
        return 84.0;
    }
    let wide = s.chars().any(|c| ('ぁ'..='ヿ').contains(&c));
    let n = s.chars().count() * if wide { 2 } else { 1 };
    match n {
        0..=16 => 38.0,
        17..=30 => 30.0,
        _ => 25.0,
    }
}

/// Arc de cercle du score, dans une boîte de 100 × 100.
fn arc(ratio: f32) -> String {
    let r = ratio.clamp(0.0, 0.9999);
    if r == 0.0 {
        return String::new();
    }
    let a = r * std::f32::consts::TAU;
    let (x, y) = (50.0 + 44.0 * a.sin(), 50.0 - 44.0 * a.cos());
    format!("M 50 6 A 44 44 0 {} 1 {x:.2} {y:.2}", i32::from(r > 0.5))
}

fn main() -> Result<(), slint::PlatformError> {
    let course = Course::load();
    let path = data_dir().join("progress.json");
    let (settings, progress, daily) = store::load(&path, &course);
    slint::BackendSelector::new()
        .backend_name("winit".into())
        .renderer_name(
            if cfg!(target_os = "ios") {
                "skia"
            } else {
                "software"
            }
            .into(),
        )
        .select()?;
    let ui = AppWindow::new()?;
    let font = if cfg!(target_os = "ios") {
        "Hiragino Sans"
    } else {
        "Yu Gothic UI"
    };
    ui.global::<Theme>().set_font(font.into());
    let app = Rc::new(RefCell::new(App {
        ui: ui.as_weak(),
        index: check::Index::new(&course.cards, Deck::V),
        dlc_index: OnceCell::new(),
        romanizer: Romanizer::new(&course),
        course,
        settings,
        progress,
        daily,
        path,
        save_error: String::new(),
        rng: Rng(now().as_nanos() as u64),
        session: None,
        generation: 0,
        holes: Vec::new(),
        answered: false,
    }));
    app.borrow_mut().show_home();

    // Relie un rappel de l'interface à une méthode de `App`.
    macro_rules! on {
        ($global:expr, $set:ident, |$a:ident $(, $p:ident)*| $body:expr) => {{
            let app = app.clone();
            $global.$set(move |$($p),*| {
                let $a = &mut *app.borrow_mut();
                $body;
            });
        }};
    }

    let home = ui.global::<Home>();
    on!(home, on_toggle_deck, |a, i| a
        .change(|s| s.decks[i as usize] = !s.decks[i as usize]));
    on!(home, on_toggle_lesson, |a, i| {
        let no = a.course.lessons[i as usize].no;
        a.change(|s| {
            let n = s.lessons.len();
            s.lessons.retain(|l| *l != no);
            if s.lessons.len() == n {
                s.lessons.push(no);
            }
        })
    });
    on!(home, on_pick_lessons, |a, which| {
        let keep = |no: u32| which == 0 || (which == 1 && no <= 80);
        let all = a.course.lessons.iter().map(|l| l.no);
        let list: Vec<u32> = all.filter(|no| keep(*no)).collect();
        a.change(|s| s.lessons = list)
    });
    on!(home, on_set_dir, |a, d| a.change(|s| s.dir = d));
    on!(home, on_set_write, |a, w| a.change(|s| s.write = w));
    on!(home, on_set_length, |a, n| a
        .change(|s| s.length = n as usize));
    on!(home, on_set_shuffle, |a, on| a.change(|s| s.shuffle = on));
    on!(home, on_set_romaji, |a, on| a.change(|s| s.romaji = on));
    on!(home, on_reset, |a| {
        a.progress.clear();
        a.change(|_| ())
    });
    on!(home, on_start, |a| a.start(None));
    on!(home, on_start_daily, |a| {
        let units = a
            .daily
            .units(&a.course, &a.settings, &a.progress, &mut a.rng);
        a.start(Some(units))
    });

    let study = ui.global::<Study>();
    study.set_particles(model(PARTICLES.iter().map(|p| (*p).into()).collect()));
    on!(study, on_quit, |a| a.go_home());
    on!(study, on_check, |a, text| a.check(&text));
    on!(study, on_dont_know, |a| a.dont_know());
    on!(study, on_next, |a| a.next());
    on!(study, on_was_right, |a| a.was_right());
    on!(study, on_reveal, |a| a.show_back(3, ""));
    on!(study, on_grade, |a, ok| a.grade(ok));
    on!(study, on_particle, |a, i| a.particle(i));
    on!(study, on_clear_hole, |a, i| a.clear_hole(i));
    let weak = ui.as_weak();
    study.on_edited(move |text| {
        if let Some(ui) = weak.upgrade() {
            let preview = check::romaji_to_hira(&text);
            ui.global::<Study>().set_preview(preview.into());
        }
    });

    let summary = ui.global::<Summary>();
    on!(summary, on_redo, |a| a.redo());
    on!(summary, on_again, |a| a.start(None));
    on!(summary, on_home, |a| a.go_home());

    // Le jour change pendant que l'accueil est affiché : les compteurs suivent.
    let timer = slint::Timer::default();
    let (tick, mut day) = (app.clone(), today());
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_secs(20),
        move || {
            if day != today() {
                day = today();
                tick.borrow_mut().show_home();
            }
        },
    );
    ui.run()
}
