use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use crate::notify::lang::Lang;

#[derive(Clone, Copy, Default, Serialize, Deserialize, Debug, PartialEq, Eq)]
pub struct Chat {
    pub admin_only: bool,
    pub lang: Lang,
}

pub struct Settings {
    path: PathBuf,
    map: Mutex<HashMap<i64, Chat>>,
}

impl Settings {
    pub fn load(path: PathBuf) -> Self {
        let map = std::fs::read(&path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        Self {
            path,
            map: Mutex::new(map),
        }
    }

    pub fn get(&self, chat: i64) -> Chat {
        self.map
            .lock()
            .unwrap()
            .get(&chat)
            .copied()
            .unwrap_or_default()
    }

    pub fn update(&self, chat: i64, change: impl FnOnce(&mut Chat)) -> Chat {
        let mut map = self.map.lock().unwrap();
        let entry = map.entry(chat).or_default();
        change(entry);
        let saved = *entry;
        self.save(&map);
        saved
    }

    fn save(&self, map: &HashMap<i64, Chat>) {
        let written = serde_json::to_vec_pretty(map)
            .map_err(|e| e.to_string())
            .and_then(|bytes| std::fs::write(&self.path, bytes).map_err(|e| e.to_string()));
        if let Err(e) = written {
            tracing::warn!("settings not saved: {e}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persists_and_reloads() {
        let path = std::env::temp_dir().join(format!("rm_settings_{}.json", std::process::id()));
        let store = Settings::load(path.clone());
        assert_eq!(store.get(-100).lang, Lang::En);
        store.update(-100, |c| {
            c.admin_only = true;
            c.lang = Lang::Hi;
        });
        let again = Settings::load(path.clone());
        assert_eq!(
            again.get(-100),
            Chat {
                admin_only: true,
                lang: Lang::Hi
            }
        );
        assert_eq!(again.get(-200), Chat::default());
        let _ = std::fs::remove_file(path);
    }
}
