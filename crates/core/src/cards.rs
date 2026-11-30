//! Les cartes, embarquées telles quelles.
use serde_json::Value;

const JSON: &str = include_str!("../../../data/cards.json");
/// Kana, kanji et DLC 1, produits par `tools/make_extra.py`.
const EXTRA: &str = include_str!("../../../data/extra.tsv");

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Deck {
    V,
    S,
    P,
    C,
    /// Hiragana
    H,
    /// Katakana
    T,
    /// Kanji usuels
    J,
    /// DLC 1
    D,
}

pub const DECKS: [(Deck, &str); 8] = [
    (Deck::V, "Vocabulaire"),
    (Deck::S, "Phrases"),
    (Deck::P, "Particules"),
    (Deck::C, "Conjugaison"),
    (Deck::H, "Hiragana"),
    (Deck::T, "Katakana"),
    (Deck::J, "Kanji"),
    (Deck::D, "DLC 1"),
];

impl Deck {
    pub fn index(self) -> usize {
        self as usize
    }
    pub fn label(self) -> &'static str {
        DECKS[self.index()].1
    }
    pub fn is_kana(self) -> bool {
        matches!(self, Deck::H | Deck::T)
    }
    /// Paquets qui apprennent à lire un signe.
    pub fn is_script(self) -> bool {
        self.is_kana() || self == Deck::J
    }
}

/// Numéro de leçon multiplié par 10 (4.5 → 45), pour rester en entiers.
pub type LessonNo = u32;

pub struct Lesson {
    pub no: LessonNo,
    pub label: String,
    pub title: String,
}

pub struct Card {
    pub id: String,
    pub deck: Deck,
    pub lessons: Vec<LessonNo>,
    pub fr: String,
    pub fr_hidden: String,
    pub kana: String,
    pub kanji: String,
    pub note: String,
    pub form: String,
    pub base: String,
    pub alts: Vec<String>,
    pub answers: Vec<Vec<String>>,
    pub filled: String,
}

impl Card {
    /// La réponse japonaise affichée (phrase complète pour les particules).
    pub fn japanese(&self) -> &str {
        if self.filled.is_empty() {
            &self.kana
        } else {
            &self.filled
        }
    }
}

pub struct Course {
    pub lessons: Vec<Lesson>,
    pub cards: Vec<Card>,
}

fn s(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

fn list(v: &Value) -> &[Value] {
    v.as_array().map_or(&[], Vec::as_slice)
}

fn no(v: &Value) -> LessonNo {
    (v.as_f64().unwrap_or(0.0) * 10.0).round() as LessonNo
}

/// Une ligne de `extra.tsv`. Ces cartes n'ont pas de leçon.
fn extra(line: &str) -> Option<Card> {
    let mut cols = line.split('\t');
    let deck = match cols.next()? {
        "h" => Deck::H,
        "t" => Deck::T,
        "j" => Deck::J,
        "d" => Deck::D,
        _ => return None,
    };
    let mut col = || cols.next().unwrap_or_default().to_string();
    Some(Card {
        id: col(),
        deck,
        lessons: Vec::new(),
        fr: col(),
        fr_hidden: String::new(),
        kana: col(),
        kanji: col(),
        note: col(),
        form: col(),
        base: String::new(),
        alts: col()
            .split('|')
            .filter(|a| !a.is_empty())
            .map(String::from)
            .collect(),
        answers: Vec::new(),
        filled: String::new(),
    })
}

impl Course {
    pub fn load() -> Course {
        // Le fichier est dans le binaire : s'il était illisible, les tests échoueraient.
        let root: Value = serde_json::from_str(JSON).unwrap_or(Value::Null);
        let lessons = list(&root["lessons"])
            .iter()
            .map(|l| Lesson {
                no: no(&l[0]),
                label: s(&l[1]),
                title: s(&l[2]),
            })
            .collect();
        let mut cards: Vec<Card> = list(&root["cards"])
            .iter()
            .map(|c| Card {
                id: s(&c["id"]),
                deck: match c["deck"].as_str() {
                    Some("s") => Deck::S,
                    Some("p") => Deck::P,
                    Some("c") => Deck::C,
                    _ => Deck::V,
                },
                lessons: list(&c["Ls"]).iter().map(no).collect(),
                fr: s(&c["fr"]),
                fr_hidden: s(&c["frHidden"]),
                kana: s(&c["kana"]),
                kanji: s(&c["kanji"]),
                note: s(&c["note"]),
                form: s(&c["form"]),
                base: s(&c["base"]),
                alts: list(&c["alts"]).iter().map(s).collect(),
                answers: list(&c["answers"])
                    .iter()
                    .map(|a| list(a).iter().map(s).collect())
                    .collect(),
                filled: s(&c["filled"]),
            })
            .collect();
        cards.extend(EXTRA.lines().filter_map(extra));
        Course { lessons, cards }
    }

    pub fn lesson(&self, no: LessonNo) -> Option<&Lesson> {
        self.lessons.iter().find(|l| l.no == no)
    }
}
