//! Répétition espacée : 6 boîtes, composition et déroulement d'une série.
use std::collections::{HashMap, HashSet, VecDeque};

use crate::cards::{Card, Course, Deck, LessonNo};

pub const DELAYS: [i64; 6] = [0, 1, 2, 4, 8, 16];
/// Boîte à partir de laquelle une carte est « acquise ».
pub const KNOWN_BOX: u8 = 4;
/// Une carte ratée revient après ce nombre d'autres cartes.
const RETRY_AFTER: usize = 3;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Dir {
    /// Français → japonais.
    F,
    /// Japonais → français.
    K,
}

/// Une carte dans un sens : c'est l'unité de progression.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct Unit {
    pub card: usize,
    pub dir: Dir,
}

pub fn key(card: &Card, dir: Dir) -> String {
    format!("{}{}", card.id, if dir == Dir::F { 'f' } else { 'k' })
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct State {
    pub level: u8,
    /// Jour (depuis 1970, heure locale) de la prochaine révision.
    pub due: i64,
}

pub type Progress = HashMap<String, State>;

pub fn answer(prev: Option<State>, right: bool, today: i64) -> State {
    let level = if right {
        (prev.map_or(0, |s| s.level) + 1).min(5)
    } else {
        0
    };
    State {
        level,
        due: today + DELAYS[usize::from(level)],
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Settings {
    pub decks: [bool; 8],
    pub lessons: Vec<LessonNo>,
    /// 0 : FR → かな, 1 : かな → FR, 2 : les deux.
    pub dir: i32,
    pub write: bool,
    pub length: usize,
    pub shuffle: bool,
    pub romaji: bool,
}

impl Settings {
    pub fn default_for(course: &Course) -> Settings {
        Settings {
            decks: [true, false, false, false, false, false, false, false],
            lessons: course.lessons.iter().map(|l| l.no).collect(),
            dir: 0,
            write: true,
            length: 20,
            shuffle: false,
            romaji: true,
        }
    }

    pub fn dirs(&self, deck: Deck) -> &'static [Dir] {
        match (deck, self.dir) {
            // Un signe se lit ; le tracer de mémoire ne vient qu'avec « Les deux ».
            (Deck::H | Deck::T | Deck::J, 0 | 1) => &[Dir::K],
            (Deck::P | Deck::C, _) | (_, 0) => &[Dir::F],
            (_, 1) => &[Dir::K],
            _ => &[Dir::F, Dir::K],
        }
    }

    pub fn units(&self, course: &Course) -> Vec<Unit> {
        let mut out = Vec::new();
        for (i, c) in course.cards.iter().enumerate() {
            if self.decks[c.deck.index()]
                && (c.lessons.is_empty() || c.lessons.iter().any(|l| self.lessons.contains(l)))
            {
                out.extend(self.dirs(c.deck).iter().map(|&dir| Unit { card: i, dir }));
            }
        }
        out
    }
}

/// Petit générateur pseudo-aléatoire (xorshift) : suffisant pour mélanger des cartes.
pub struct Rng(pub u64);

impl Rng {
    pub fn below(&mut self, n: usize) -> usize {
        self.0 |= u64::from(self.0 == 0);
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 16) as usize) % n.max(1)
    }

    pub fn shuffle<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            let j = self.below(i + 1);
            v.swap(i, j);
        }
    }
}

/// La série en construction. Une carte n'y apparaît dans ses deux sens que si `twice`.
struct Picks {
    units: Vec<Unit>,
    used: HashSet<usize>,
    twice: bool,
}

impl Picks {
    fn push(&mut self, u: Unit, limit: usize) -> bool {
        let free = if self.twice {
            !self.units.contains(&u)
        } else {
            !self.used.contains(&u.card)
        };
        let ok = free && self.units.len() < limit;
        if ok {
            self.used.insert(u.card);
            self.units.push(u);
        }
        ok
    }
}

/// Cartes dues d'abord (environ 60 %), puis nouvelles en alternant les paquets, puis le reste.
pub fn compose(
    course: &Course,
    settings: &Settings,
    progress: &Progress,
    today: i64,
    rng: &mut Rng,
) -> Vec<Unit> {
    let n = settings.length;
    let mut seen: Vec<(i64, Unit)> = Vec::new();
    let mut fresh: [Vec<Unit>; 8] = Default::default();
    for u in settings.units(course) {
        let c = &course.cards[u.card];
        match progress.get(&key(c, u.dir)) {
            Some(s) => seen.push((s.due, u)),
            None => fresh[c.deck.index()].push(u),
        }
    }
    // Mélanger puis trier (tri stable) : à égalité, l'ordre est tiré au sort.
    rng.shuffle(&mut seen);
    seen.sort_by_key(|(due, _)| *due);
    for list in &mut fresh {
        rng.shuffle(list);
        if !settings.shuffle {
            list.sort_by_key(|u| (course.cards[u.card].lessons.first().copied(), u.card));
        }
    }
    let mut picks = Picks {
        units: Vec::new(),
        used: HashSet::new(),
        twice: false,
    };
    for &(_, u) in seen.iter().filter(|s| s.0 <= today) {
        picks.push(u, (n * 6).div_ceil(10));
    }
    for twice in [false, true] {
        picks.twice = twice;
        let mut queues: Vec<VecDeque<Unit>> =
            fresh.iter().map(|l| l.iter().copied().collect()).collect();
        while picks.units.len() < n && queues.iter().any(|q| !q.is_empty()) {
            for q in &mut queues {
                while let Some(u) = q.pop_front() {
                    if picks.push(u, n) {
                        break;
                    }
                }
            }
        }
        // S'il manque de nouvelles cartes : les dues restantes, puis les pas encore dues.
        for &(_, u) in &seen {
            picks.push(u, n);
        }
    }
    picks.units
}

#[derive(Clone, Copy)]
struct Item {
    unit: Unit,
    retry: bool,
}

/// Une série en cours.
pub struct Session {
    queue: VecDeque<Item>,
    pub total: usize,
    pub done: usize,
    pub right: usize,
    pub missed: Vec<Unit>,
    /// État de la carte courante avant la réponse, pour « J'avais juste ».
    before: Option<Option<State>>,
    last_ok: bool,
}

impl Session {
    pub fn new(units: Vec<Unit>) -> Session {
        Session {
            total: units.len(),
            queue: units
                .into_iter()
                .map(|unit| Item { unit, retry: false })
                .collect(),
            done: 0,
            right: 0,
            missed: Vec::new(),
            before: None,
            last_ok: false,
        }
    }

    pub fn current(&self) -> Option<Unit> {
        self.queue.front().map(|i| i.unit)
    }

    pub fn is_retry(&self) -> bool {
        self.queue.front().is_some_and(|i| i.retry)
    }

    /// Enregistre la réponse de la carte courante, sans passer à la suivante.
    pub fn answer(&mut self, course: &Course, progress: &mut Progress, ok: bool, today: i64) {
        let Some(&item) = self.queue.front() else {
            return;
        };
        if self.before.is_some() {
            return;
        }
        let k = key(&course.cards[item.unit.card], item.unit.dir);
        let prev = progress.get(&k).copied();
        self.before = Some(prev);
        self.last_ok = ok;
        progress.insert(k, answer(prev, ok, today));
        if !item.retry {
            self.done += 1;
            self.right += usize::from(ok);
            if !ok {
                self.missed.push(item.unit);
            }
        }
        if !ok {
            let at = (RETRY_AFTER + 1).min(self.queue.len());
            let retry = Item {
                unit: item.unit,
                retry: true,
            };
            self.queue.insert(at, retry);
        }
    }

    /// « J'avais juste » : la réponse qui vient d'être comptée fausse est recomptée juste.
    pub fn override_right(&mut self, course: &Course, progress: &mut Progress, today: i64) {
        let (Some(&item), Some(prev)) = (self.queue.front(), self.before) else {
            return;
        };
        if self.last_ok {
            return;
        }
        self.last_ok = true;
        let k = key(&course.cards[item.unit.card], item.unit.dir);
        progress.insert(k, answer(prev, true, today));
        // La copie insérée par `answer` : 4 places plus loin, ou en fin de file.
        self.queue
            .remove((RETRY_AFTER + 1).min(self.queue.len() - 1));
        if !item.retry {
            self.right += 1;
            self.missed.retain(|u| *u != item.unit);
        }
    }

    pub fn next(&mut self) {
        self.queue.pop_front();
        self.before = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retry_and_override() {
        let course = Course::load();
        let unit = |card| Unit { card, dir: Dir::F };
        let mut p = Progress::new();
        let mut s = Session::new((0..6).map(unit).collect());
        s.answer(&course, &mut p, false, 100);
        s.next();
        for _ in 0..3 {
            s.answer(&course, &mut p, true, 100);
            s.next();
        }
        assert!(s.is_retry() && s.current() == Some(unit(0)));
        s.answer(&course, &mut p, true, 100);
        s.next();
        assert_eq!((s.done, s.right, s.missed.len()), (4, 3, 1));
        s.answer(&course, &mut p, false, 100);
        s.override_right(&course, &mut p, 100);
        s.next();
        assert_eq!((s.done, s.right, s.missed.len()), (5, 4, 1));
        let k = key(&course.cards[4], Dir::F);
        assert_eq!(p[&k], State { level: 1, due: 101 });
        s.next();
        assert!(s.current().is_none());
    }

    #[test]
    fn series_mix() {
        let course = Course::load();
        let mut st = Settings::default_for(&course);
        st.decks = [true, true, true, true, false, false, false, false];
        st.dir = 2;
        let mut p = Progress::new();
        for c in course.cards.iter().take(50) {
            p.insert(key(c, Dir::F), State { level: 0, due: 10 });
        }
        let out = compose(&course, &st, &p, 100, &mut Rng(7));
        let due = |u: &&Unit| p.contains_key(&key(&course.cards[u.card], u.dir));
        assert_eq!(out.len(), 20);
        assert_eq!(out.iter().filter(due).count(), 12);
        let cards: HashSet<usize> = out.iter().map(|u| u.card).collect();
        assert_eq!(cards.len(), 20);
    }
}
