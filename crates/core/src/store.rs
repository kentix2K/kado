//! Sauvegarde locale : un seul fichier JSON, écrit à côté puis renommé (jamais à moitié écrit).
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;

use serde_json::{Map, Value, json};

use crate::cards::Course;
use crate::srs::{Daily, Progress, Settings, State};

pub fn save(
    path: &Path,
    settings: &Settings,
    progress: &Progress,
    daily: &Daily,
) -> io::Result<()> {
    let cards: Map<String, Value> = progress
        .iter()
        .map(|(k, s)| (k.clone(), json!([s.level, s.due])))
        .collect();
    let root = json!({
        "version": 1,
        "settings": {
            "decks": settings.decks, "lessons": settings.lessons, "dir": settings.dir,
            "write": settings.write, "length": settings.length,
            "shuffle": settings.shuffle, "romaji": settings.romaji,
        },
        "progress": cards,
        "daily": { "day": daily.day, "ids": daily.ids },
    });
    let tmp = path.with_extension("tmp");
    let mut f = File::create(&tmp)?;
    f.write_all(root.to_string().as_bytes())?;
    f.sync_all()?;
    drop(f);
    fs::rename(&tmp, path)
}

pub fn load(path: &Path, course: &Course) -> (Settings, Progress, Daily) {
    let mut settings = Settings::default_for(course);
    let mut progress = Progress::new();
    let mut daily = Daily::default();
    let Ok(bytes) = fs::read(path) else {
        return (settings, progress, daily);
    };
    let Ok(root) = serde_json::from_slice::<Value>(&bytes) else {
        // Fichier abîmé : on le garde de côté avant de repartir de zéro.
        let _ = fs::copy(path, path.with_extension("damaged"));
        return (settings, progress, daily);
    };
    let s = &root["settings"];
    if let Some(d) = s["decks"].as_array() {
        for (i, v) in d.iter().take(8).enumerate() {
            settings.decks[i] = v.as_bool().unwrap_or(false);
        }
    }
    if let Some(l) = s["lessons"].as_array() {
        settings.lessons = l.iter().filter_map(|v| Some(v.as_u64()? as u32)).collect();
    }
    settings.dir = s["dir"].as_i64().unwrap_or(0).clamp(0, 2) as i32;
    settings.write = s["write"].as_bool().unwrap_or(true);
    settings.length = s["length"].as_u64().unwrap_or(20).clamp(1, 100) as usize;
    settings.shuffle = s["shuffle"].as_bool().unwrap_or(false);
    settings.romaji = s["romaji"].as_bool().unwrap_or(true);
    for (k, v) in root["progress"].as_object().into_iter().flatten() {
        if let (Some(level), Some(due)) = (v[0].as_u64(), v[1].as_i64()) {
            let level = level.min(5) as u8;
            progress.insert(k.clone(), State { level, due });
        }
    }
    let d = &root["daily"];
    daily.day = d["day"].as_i64().unwrap_or(0);
    daily.ids = d["ids"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| Some(v.as_str()?.to_string()))
        .collect();
    (settings, progress, daily)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let course = Course::load();
        assert_eq!(
            (course.cards.len(), course.lessons.len()),
            (1324 + 12365, 20)
        );
        let dir = std::env::temp_dir().join(format!("kado-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("progress.json");
        let mut settings = Settings::default_for(&course);
        settings.lessons = vec![0, 45];
        settings.dir = 2;
        let state = State {
            level: 3,
            due: 20800,
        };
        let progress = Progress::from([("4v57e9mltf".to_string(), state)]);
        let daily = Daily {
            day: 20800,
            ids: vec!["d1319210".into(), "j65e5".into()],
        };
        for _ in 0..2 {
            save(&path, &settings, &progress, &daily).unwrap();
        }
        assert_eq!(load(&path, &course), (settings, progress, daily));
        fs::remove_dir_all(dir).unwrap();
    }
}
