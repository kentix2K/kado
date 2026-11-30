//! Liste les réponses où une voyelle longue est ambiguë, pour relire les rōmaji à l'œil.
use kado_core::{cards::Course, romaji::Romanizer};
fn main() {
    let course = Course::load();
    let r = Romanizer::new(&course);
    for c in &course.cards {
        let k = if c.filled.is_empty() {
            &c.kana
        } else {
            &c.filled
        };
        let out = r.romaji(k, false);
        if ['ō', 'ū'].iter().any(|v| out.contains(*v)) {
            println!("{k} {out}");
        }
    }
}
