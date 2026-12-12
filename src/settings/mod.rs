// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use crate::notify::lang::{Locales, Words};

fn english() -> String {
    "en".into()
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq, Eq)]
pub struct Chat {
    #[serde(default)]
    pub admin_only: bool,
    #[serde(default = "english")]
    pub lang: String,
    #[serde(default)]
    pub clean: bool,
    #[serde(default)]
    pub auth: Vec<i64>,
    #[serde(default)]
    pub autoplay: bool,
}

impl Default for Chat {
    fn default() -> Self {
        Self {
            admin_only: false,
            lang: english(),
            clean: false,
            auth: Vec::new(),
            autoplay: false,
        }
    }
}

pub struct Settings {
    path: PathBuf,
    map: Mutex<HashMap<i64, Chat>>,
    locales: Locales,
}

impl Settings {
    pub fn load(path: PathBuf, locales: Locales) -> Self {
        let map = std::fs::read(&path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        Self {
            path,
            map: Mutex::new(map),
            locales,
        }
    }

    pub fn get(&self, chat: i64) -> Chat {
        self.map
            .lock()
            .unwrap()
            .get(&chat)
            .cloned()
            .unwrap_or_default()
    }

    pub fn words(&self, chat: i64) -> &'static Words {
        let map = self.map.lock().unwrap();
        self.locales
            .get(map.get(&chat).map_or("en", |c| c.lang.as_str()))
    }

    pub fn default_words(&self) -> &'static Words {
        self.locales.get("en")
    }

    pub fn locales(&self) -> &Locales {
        &self.locales
    }

    pub fn update(&self, chat: i64, change: impl FnOnce(&mut Chat)) -> Chat {
        let mut map = self.map.lock().unwrap();
        let entry = map.entry(chat).or_default();
        change(entry);
        let saved = entry.clone();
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

    fn store(path: PathBuf) -> Settings {
        Settings::load(
            path,
            Locales::load(std::path::Path::new("/nonexistent")).unwrap(),
        )
    }

    #[test]
    fn persists_and_reloads() {
        let path = std::env::temp_dir().join(format!("rm_settings_{}.json", std::process::id()));
        let first = store(path.clone());
        assert_eq!(first.get(-100), Chat::default());
        first.update(-100, |c| {
            c.admin_only = true;
            c.lang = "hi".into();
            c.auth.push(7);
        });
        let again = store(path.clone());
        let chat = again.get(-100);
        assert_eq!(
            (chat.admin_only, chat.lang.as_str(), chat.auth.clone()),
            (true, "hi", vec![7])
        );
        assert_eq!(again.get(-200), Chat::default());
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn old_files_without_new_fields_still_load() {
        let path = std::env::temp_dir().join(format!("rm_old_{}.json", std::process::id()));
        std::fs::write(&path, r#"{"-5":{"admin_only":true,"lang":"es"}}"#).unwrap();
        let chat = store(path.clone()).get(-5);
        assert_eq!(
            (chat.admin_only, chat.lang.as_str(), chat.clean),
            (true, "es", false)
        );
        let _ = std::fs::remove_file(path);
    }
}
