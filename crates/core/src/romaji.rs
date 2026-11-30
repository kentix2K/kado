//! Kana → rōmaji (Hepburn) : ō et ū longs, っ double la consonne, は reste « ha ».
use crate::cards::{Course, Deck};
use crate::check::{kata_to_hira, vowel_of};

/// Mots du cours qui commencent par う ou お : après une particule (の, と, も), leur
/// première voyelle n'allonge pas la précédente (つくえのうえ → tsukuenoue, pas tsukuenōe).
pub struct Romanizer {
    words: Vec<Vec<char>>,
}

fn mora(c: char) -> Option<&'static str> {
    const T: [(&str, &str); 16] = [
        ("あいうえお", "a i u e o"),
        ("かきくけこ", "ka ki ku ke ko"),
        ("がぎぐげご", "ga gi gu ge go"),
        ("さしすせそ", "sa shi su se so"),
        ("ざじずぜぞ", "za ji zu ze zo"),
        ("たちつてと", "ta chi tsu te to"),
        ("だぢづでど", "da ji zu de do"),
        ("なにぬねの", "na ni nu ne no"),
        ("はひふへほ", "ha hi fu he ho"),
        ("ばびぶべぼ", "ba bi bu be bo"),
        ("ぱぴぷぺぽ", "pa pi pu pe po"),
        ("まみむめも", "ma mi mu me mo"),
        ("やゆよ", "ya yu yo"),
        ("らりるれろ", "ra ri ru re ro"),
        ("わをゔ", "wa o vu"),
        ("ぁぃぅぇぉゃゅょ", "a i u e o ya yu yo"),
    ];
    T.iter().find_map(|(k, r)| {
        let i = k.chars().position(|x| x == c)?;
        r.split(' ').nth(i)
    })
}

/// Syllabe à petite voyelle (しゃ → sha, ふぁ → fa, てぃ → ti).
fn combined(c: char, small: char) -> Option<String> {
    let r = mora(c)?;
    let v = match small {
        'ゃ' | 'ぁ' => "a",
        'ゅ' | 'ぅ' => "u",
        'ょ' | 'ぉ' => "o",
        'ぃ' => "i",
        'ぇ' => "e",
        _ => return None,
    };
    let stem = if c == 'う' { "w" } else { &r[..r.len() - 1] };
    let y = "ゃゅょ".contains(small) && !matches!(c, 'し' | 'ち' | 'じ' | 'ぢ');
    Some(format!("{stem}{}{v}", if y { "y" } else { "" }))
}

fn macron(v: char) -> char {
    match v {
        'a' => 'ā',
        'i' => 'ī',
        'u' => 'ū',
        'e' => 'ē',
        'o' => 'ō',
        c => c,
    }
}

fn is_kata(c: char) -> bool {
    ('ァ'..='ヿ').contains(&c)
}

impl Romanizer {
    pub fn new(course: &Course) -> Romanizer {
        let words = course
            .cards
            .iter()
            .filter(|c| c.deck == Deck::V)
            .flat_map(|c| c.kana.split('／'))
            .map(|w| w.trim_end_matches('。'))
            .map(|w| w.strip_suffix("ます").unwrap_or(w))
            // おもしろい → おもしろ, pour reconnaître aussi おもしろくない.
            .map(|w| match w.strip_suffix('い') {
                Some(stem) if w.chars().count() >= 4 => stem,
                _ => w,
            })
            .map(|w| kata_to_hira(w).chars().collect())
            .filter(|w: &Vec<char>| w.len() >= 2 && matches!(w[0], 'う' | 'お'))
            .collect();
        Romanizer { words }
    }

    /// う ou お à la position `i` commence-t-il un nouveau mot ?
    fn starts_word(&self, s: &[char], i: usize) -> bool {
        matches!(s[i - 1], 'の' | 'と' | 'も' | 'ど')
            && self.words.iter().any(|w| s[i..].starts_with(w))
    }

    /// `verb` : verbe à la forme dictionnaire, dont le う final n'allonge rien (omou, suu).
    pub fn romaji(&self, kana: &str, verb: bool) -> String {
        let raw: Vec<char> = kana.chars().collect();
        let s: Vec<char> = kata_to_hira(kana).chars().collect();
        let mut out = String::new();
        let mut double = false;
        let mut i = 0;
        while i < s.len() {
            let c = s[i];
            if c == 'っ' {
                double = true;
                i += 1;
                continue;
            }
            let prev = if i > 0 { s[i - 1] } else { ' ' };
            let last = out.chars().last().unwrap_or(' ');
            let next = s.get(i + 1).copied().unwrap_or(' ');
            let candidate = match c {
                'う' => {
                    (last == 'o' || last == 'u')
                        && !(verb && i + 1 == s.len())
                        && !"ぃぇぉ".contains(next)
                }
                'お' => last == 'o',
                _ => false,
            };
            let lengthens = (c == 'ー' && "aiueo".contains(last))
                || (candidate
                    && prev != 'を'
                    && vowel_of(prev).is_some()
                    // Un changement d'écriture (hiragana → katakana) sépare deux mots.
                    && is_kata(raw[i]) == is_kata(raw[i - 1])
                    && !self.starts_word(&s, i));
            if lengthens {
                out.pop();
                out.push(macron(last));
                i += 1;
                continue;
            }
            if c == 'ん' {
                out.push('n');
                if "あいうえおやゆよ".contains(next) {
                    out.push('\'');
                }
                i += 1;
                continue;
            }
            let syllable = match combined(c, next) {
                Some(r) => {
                    i += 1;
                    Some(r)
                }
                None => mora(c).map(String::from),
            };
            i += 1;
            match syllable {
                Some(r) => {
                    let first = r.chars().next().unwrap_or(' ');
                    if double && !"aiueo".contains(first) {
                        // Hepburn : っち → tchi.
                        out.push(if first == 'c' { 't' } else { first });
                    }
                    out.push_str(&r);
                }
                None => match c {
                    '。' | '．' => out.push_str(". "),
                    '、' | '，' => out.push_str(", "),
                    '？' => out.push_str("? "),
                    '！' => out.push_str("! "),
                    '／' => out.push_str(" / "),
                    '　' | '・' => out.push(' '),
                    '～' => out.push('~'),
                    '＿' => out.push('_'),
                    c => out.push(c),
                },
            }
            double = false;
        }
        out.trim().to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hepburn() {
        let r = Romanizer::new(&Course::load());
        for (k, want) in [
            ("とうきょう", "tōkyō"),
            ("きって", "kitte"),
            ("まっち", "matchi"),
            ("ざっし", "zasshi"),
            ("コーヒー", "kōhī"),
            ("がくせいです。", "gakuseidesu."),
            ("わたしは", "watashiha"),
            ("きんようび", "kin'yōbi"),
            ("ほん", "hon"),
            ("じゅぎょう", "jugyō"),
            ("おおきい", "ōkii"),
            ("ゆうびん", "yūbin"),
            ("パーティー", "pātī"),
            ("ほんをおくります", "honookurimasu"),
            ("つくえのうえ", "tsukuenoue"),
            ("チーズとオレンジ", "chīzutoorenji"),
            ("どちらもおもしろくない", "dochiramoomoshirokunai"),
            ("おとうと", "otōto"),
            ("しろ／ホワイト", "shiro / howaito"),
            ("おちゃ", "ocha"),
            ("りゅうがくせい", "ryūgakusei"),
        ] {
            assert_eq!(r.romaji(k, false), want, "{k}");
        }
        assert_eq!(r.romaji("おもう", true), "omou");
    }

    /// Aucun kana ne reste dans le rōmaji d'une carte.
    #[test]
    fn all_cards_convert() {
        let course = Course::load();
        let r = Romanizer::new(&course);
        for c in &course.cards {
            let out = r.romaji(c.japanese(), false);
            let left = out.chars().any(|c| ('ぁ'..='ヿ').contains(&c));
            assert!(!left, "{} → {out}", c.kana);
        }
    }
}
