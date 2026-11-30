//! Correction des réponses : portage de `reference/reference_logic.js`, fonction par fonction.
use std::collections::{HashMap, HashSet};

use unicode_normalization::UnicodeNormalization;

use crate::cards::{Card, Deck};

#[rustfmt::skip]
const ROWS: [(&str, &str); 13] = [
    ("", "あいうえお"), ("k", "かきくけこ"), ("g", "がぎぐげご"), ("s", "さしすせそ"),
    ("z", "ざじずぜぞ"), ("t", "たちつてと"), ("d", "だぢづでど"), ("n", "なにぬねの"),
    ("h", "はひふへほ"), ("b", "ばびぶべぼ"), ("p", "ぱぴぷぺぽ"), ("m", "まみむめも"),
    ("r", "らりるれろ"),
];
#[rustfmt::skip]
const YOON: [(&str, char); 15] = [
    ("ky", 'き'), ("gy", 'ぎ'), ("sh", 'し'), ("sy", 'し'), ("ch", 'ち'), ("ty", 'ち'),
    ("j", 'じ'), ("jy", 'じ'), ("zy", 'じ'), ("ny", 'に'), ("hy", 'ひ'), ("by", 'び'),
    ("py", 'ぴ'), ("my", 'み'), ("ry", 'り'),
];
#[rustfmt::skip]
const EXTRA: [(&str, &str); 24] = [
    ("ya", "や"), ("yu", "ゆ"), ("yo", "よ"), ("wa", "わ"), ("wo", "を"),
    ("shi", "し"), ("chi", "ち"), ("tsu", "つ"), ("fu", "ふ"), ("ji", "じ"),
    ("she", "しぇ"), ("che", "ちぇ"), ("je", "じぇ"),
    ("fa", "ふぁ"), ("fi", "ふぃ"), ("fe", "ふぇ"), ("fo", "ふぉ"),
    ("thi", "てぃ"), ("dhi", "でぃ"), ("wi", "うぃ"), ("we", "うぇ"),
    ("va", "ゔぁ"), ("vi", "ゔぃ"), ("vu", "ゔ"),
];

thread_local! {
    static ROMAJI: HashMap<String, String> = {
        let mut m = HashMap::new();
        for (c, row) in ROWS {
            for (v, k) in "aiueo".chars().zip(row.chars()) {
                m.insert(format!("{c}{v}"), k.to_string());
            }
        }
        for (c, k) in YOON {
            for (v, small) in [('a', 'ゃ'), ('u', 'ゅ'), ('o', 'ょ')] {
                m.insert(format!("{c}{v}"), format!("{k}{small}"));
            }
        }
        for (r, k) in EXTRA.into_iter().chain([("ve", "ゔぇ"), ("vo", "ゔぉ")]) {
            m.insert(r.into(), k.into());
        }
        m
    };
}

pub fn vowel_of(c: char) -> Option<char> {
    Some(match c {
        _ if "あかがさざただなはばぱまやらわぁゃ".contains(c) => 'あ',
        _ if "いきぎしじちぢにひびぴみりぃ".contains(c) => 'い',
        _ if "うくぐすずつづぬふぶぷむゆるぅゅ".contains(c) => 'う',
        _ if "えけげせぜてでねへべぺめれぇ".contains(c) => 'え',
        _ if "おこごそぞとどのほぼぽもよろをぉょ".contains(c) => 'お',
        _ => return None,
    })
}

pub fn romaji_to_hira(input: &str) -> String {
    let mut low = String::new();
    for c in input.to_lowercase().chars() {
        match c {
            'ā' => low.push_str("aa"),
            'ī' => low.push_str("ii"),
            'ū' => low.push_str("uu"),
            'ē' => low.push_str("ee"),
            'ō' => low.push_str("ou"),
            c => low.push(c),
        }
    }
    let s: Vec<char> = low.chars().collect();
    let at = |i: usize| s.get(i).copied().unwrap_or('\0');
    let mut out = String::new();
    let mut i = 0;
    while i < s.len() {
        let c = s[i];
        if !(c.is_ascii_lowercase() || c == '\'' || c == '-') {
            out.push(c);
            i += 1;
        } else if c == '-' {
            out.push('ー');
            i += 1;
        } else if c == '\'' {
            i += 1;
        } else if ("bcdfghjkmpqrstvwyz".contains(c) && at(i + 1) == c)
            || (c == 't' && at(i + 1) == 'c' && at(i + 2) == 'h')
        {
            out.push('っ');
            i += 1;
        } else if let Some((len, k)) = [3, 2, 1].into_iter().find_map(|len| {
            let key: String = s.get(i..i + len)?.iter().collect();
            ROMAJI.with(|m| m.get(&key).map(|k| (len, k.clone())))
        }) {
            out.push_str(&k);
            i += len;
        } else if c == 'n' {
            out.push('ん');
            let skip = at(i + 1) == 'n' && !"aiueoy".contains(at(i + 2));
            i += if skip { 2 } else { 1 };
        } else {
            out.push(c);
            i += 1;
        }
    }
    out
}

pub fn kata_to_hira(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'ァ'..='ヶ' => char::from_u32(c as u32 - 0x60).unwrap_or(c),
            c => c,
        })
        .collect()
}

/// `\s` de JavaScript.
fn js_space(c: char) -> bool {
    (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}'
}

/// Forme de comparaison d'une réponse en kana.
pub fn norm_kana(s: &str) -> String {
    let s = kata_to_hira(&romaji_to_hira(s));
    let mut out = String::new();
    for c in s.chars() {
        if js_space(c) || "。、．，,.!?！？・「」『』（）()~～＿…:;«»\"".contains(c)
        {
            continue;
        }
        if c == 'ー' {
            out.push(out.chars().last().and_then(vowel_of).unwrap_or('ー'));
        } else {
            out.push(c);
        }
    }
    let s = out.replace("じゃあり", "ではあり");
    s.strip_prefix("わたしは")
        .unwrap_or(&s)
        .replace("にいき", "へいき")
        .replace("にかえり", "へかえり")
}

/// Remplace chaque « (…) » par une espace.
fn drop_parens(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(a) = rest.find('(') {
        let Some(b) = rest[a..].find(')') else { break };
        out.push_str(&rest[..a]);
        out.push(' ');
        rest = &rest[a + b + 1..];
    }
    out + rest
}

fn squeeze(s: &str) -> String {
    let words: Vec<&str> = s.split(js_space).filter(|w| !w.is_empty()).collect();
    words.join(" ")
}

/// Forme de comparaison d'une réponse en français.
/// `strip` : sans article ni « se », « être » en tête.
pub fn norm_fr(s: &str, strip: bool) -> String {
    let s = drop_parens(&s.to_lowercase().replace('œ', "oe")).replace(['’', '`'], "'");
    let s = s.replace(['.', ',', ';', ':', '!', '?', '«', '»', '"', '…'], " ");
    let mut s = squeeze(&s);
    if strip {
        const WORDS: [&str; 14] = [
            "le ", "la ", "les ", "un ", "une ", "des ", "du ", "de la ", "de ", "se ", "à ",
            "au ", "aux ", "être ",
        ];
        loop {
            let before = s.len();
            for group in [&WORDS[..], &["l'", "d'", "s'"][..]] {
                if let Some(r) = group.iter().find_map(|w| s.strip_prefix(w)) {
                    s = r.to_string();
                }
            }
            if s.len() == before {
                break;
            }
        }
    }
    let s: String = s
        .nfd()
        .filter(|c| !('\u{300}'..='\u{36f}').contains(c))
        .map(|c| match c {
            'a'..='z' | '0'..='9' => c,
            _ => ' ',
        })
        .collect();
    squeeze(&s)
}

fn push_unique(list: &mut Vec<String>, s: String) {
    if !s.is_empty() && !list.contains(&s) {
        list.push(s);
    }
}

pub fn fr_variants(s: &str) -> Vec<String> {
    let mut v = Vec::new();
    push_unique(&mut v, norm_fr(s, false));
    push_unique(&mut v, norm_fr(s, true));
    v
}

pub fn levenshtein(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut cur = vec![i + 1];
        for (j, cb) in b.iter().enumerate() {
            let swap = prev[j] + usize::from(ca != cb);
            cur.push((prev[j + 1] + 1).min(cur[j] + 1).min(swap));
        }
        prev = cur;
    }
    prev[b.len()]
}

/// Le français est une phrase (il finit par `.`, `?` ou `!`, parenthèse finale mise à part).
pub fn is_phrase(fr: &str) -> bool {
    let mut s = fr;
    if let Some(body) = fr.trim_end().strip_suffix(')') {
        let from = body.rfind(')').map_or(0, |i| i + 1);
        if let Some(a) = body[from..].find('(') {
            s = body[..from + a].trim_end();
        }
    }
    s.ends_with(['.', '?', '!'])
}

pub fn fr_alternatives(card: &Card) -> Vec<String> {
    let main = drop_parens(&card.fr);
    let mut parts: Vec<&str> = if is_phrase(&card.fr) {
        vec![&main]
    } else {
        main.split([',', ';', '/']).collect()
    };
    if !card.fr_hidden.is_empty() {
        parts.extend(card.fr_hidden.split(','));
    }
    let mut out = Vec::new();
    for v in parts.into_iter().flat_map(fr_variants) {
        push_unique(&mut out, v);
    }
    out
}

pub fn kana_alternatives(card: &Card) -> Vec<String> {
    let mut out = Vec::new();
    let alts = card.alts.iter().map(String::as_str);
    for k in card.kana.split('／').chain(alts) {
        push_unique(&mut out, norm_kana(k));
    }
    out
}

/// Synonymes du cours : même français → autres mots, même kana → autres sens.
#[derive(Default)]
pub struct Index {
    fr_to_kana: HashMap<String, HashSet<String>>,
    kana_to_fr: HashMap<String, HashSet<String>>,
}

impl Index {
    /// Les synonymes d'un paquet : ceux du cours ne dépendent pas du DLC.
    pub fn new(cards: &[Card], deck: Deck) -> Index {
        let mut ix = Index::default();
        for c in cards.iter().filter(|c| c.deck == deck) {
            let (fr, kana) = (fr_alternatives(c), kana_alternatives(c));
            for f in &fr {
                let set = ix.fr_to_kana.entry(f.clone()).or_default();
                set.extend(kana.iter().cloned());
            }
            for k in &kana {
                let set = ix.kana_to_fr.entry(k.clone()).or_default();
                set.extend(fr.iter().cloned());
            }
        }
        ix
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Verdict {
    Wrong,
    Right,
    /// Juste, mais autre réponse que celle de la carte.
    Other,
}

pub fn check_kana(card: &Card, input: &str, index: &Index) -> Verdict {
    let given = norm_kana(input);
    if given.is_empty() {
        return Verdict::Wrong;
    }
    if kana_alternatives(card).contains(&given) {
        return Verdict::Right;
    }
    if card.deck == Deck::D || (card.deck == Deck::V && !card.fr.contains('(')) {
        for f in fr_alternatives(card) {
            if index.fr_to_kana.get(&f).is_some_and(|s| s.contains(&given)) {
                return Verdict::Other;
            }
        }
    }
    Verdict::Wrong
}

/// Lecture d'un kana : en rōmaji, Hepburn ou variante.
pub fn check_reading(card: &Card, input: &str) -> Verdict {
    let given = input.trim().to_lowercase().replace('’', "'");
    if given == card.fr || card.alts.contains(&given) {
        Verdict::Right
    } else {
        Verdict::Wrong
    }
}

fn near(a: &str, b: &str) -> bool {
    if a == b {
        return true;
    }
    let digit = |s: &str| s.bytes().any(|c| c.is_ascii_digit());
    if digit(a) || digit(b) {
        return false;
    }
    let tol = match a.len().min(b.len()) {
        10.. => 2,
        5.. => 1,
        _ => 0,
    };
    tol > 0 && levenshtein(a, b) <= tol
}

pub fn check_fr(card: &Card, input: &str, index: &Index) -> Verdict {
    let given = fr_variants(input);
    let hit = |a: &String| given.iter().any(|g| near(a, g));
    if fr_alternatives(card).iter().any(hit) {
        return Verdict::Right;
    }
    for k in kana_alternatives(card) {
        if index.kana_to_fr.get(&k).is_some_and(|s| s.iter().any(hit)) {
            return Verdict::Other;
        }
    }
    Verdict::Wrong
}

/// Chaque trou est corrigé séparément.
pub fn check_particles(card: &Card, given: &[String]) -> Vec<bool> {
    let ok = |(i, alts): (usize, &Vec<String>)| {
        let g = given.get(i).map_or("", |g| g.trim());
        alts.iter().any(|a| a == g)
    };
    card.answers.iter().enumerate().map(ok).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::Course;

    #[test]
    fn extra_decks() {
        let course = Course::load();
        let card = |id: &str| course.cards.iter().find(|c| c.id == id).unwrap();
        for (id, text, ok) in [
            ("t30ac", "GA ", true),
            ("t30ac", "ka", false),
            ("h3062", "ji", true),
            ("h3062", "di", true),
            ("t30ad30e3", "kya", true),
            ("t30c730a3", "dhi", true),
            ("h3057", "si", true),
        ] {
            assert_eq!(check_reading(card(id), text) == Verdict::Right, ok, "{id}");
        }
        // Chaque carte accepte sa propre réponse.
        let ix = Index::new(&course.cards, Deck::D);
        for c in course.cards.iter().filter(|c| c.lessons.is_empty()) {
            if c.deck.is_kana() {
                assert_eq!(check_reading(c, &c.fr), Verdict::Right);
                continue;
            }
            let fr = drop_parens(&c.fr);
            let fr = fr.split([',', ';', '/']).find(|f| !f.trim().is_empty());
            let fr = fr.unwrap();
            assert_ne!(check_fr(c, fr, &ix), Verdict::Wrong, "{} {fr}", c.kana);
            if c.deck == Deck::D {
                assert_eq!(check_kana(c, &c.kana, &ix), Verdict::Right, "{}", c.kana);
            }
        }
    }
}
