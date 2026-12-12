// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::collections::HashMap;
use std::path::Path;

use anyhow::{Context, Result};

use super::Words;

const BUILT_IN: [(&str, &str); 3] = [
    ("en", include_str!("../../../locales/en.yml")),
    ("hi", include_str!("../../../locales/hi.yml")),
    ("es", include_str!("../../../locales/es.yml")),
];

type Table = HashMap<String, String>;

pub struct Locales {
    map: HashMap<String, &'static Words>,
    fallback: &'static Words,
}

impl Locales {
    pub fn load(dir: &Path) -> Result<Self> {
        let base = parse("en", BUILT_IN[0].1)?;
        let mut map = HashMap::new();
        for (code, text) in BUILT_IN {
            map.insert(code.to_owned(), build(&base, code, text)?);
        }
        for (code, text) in external(dir) {
            match build(&base, &code, &text) {
                Ok(words) => {
                    map.insert(code, words);
                }
                Err(e) => tracing::warn!("locale {code} skipped: {e:#}"),
            }
        }
        let fallback = map.get("en").copied().context("english locale missing")?;
        Ok(Self { map, fallback })
    }

    pub fn get(&self, code: &str) -> &'static Words {
        self.map.get(code).copied().unwrap_or(self.fallback)
    }

    pub fn has(&self, code: &str) -> bool {
        self.map.contains_key(code)
    }

    pub fn codes(&self) -> String {
        let mut codes: Vec<&str> = self.map.keys().map(String::as_str).collect();
        codes.sort_unstable();
        codes.join(", ")
    }
}

fn parse(code: &str, text: &str) -> Result<Table> {
    serde_yaml_ng::from_str(text).with_context(|| format!("locale {code} is not valid"))
}

fn build(base: &Table, code: &str, text: &str) -> Result<&'static Words> {
    let mut table = base.clone();
    table.extend(parse(code, text)?);
    Ok(Box::leak(Box::new(Words::build(&table)?)))
}

fn external(dir: &Path) -> Vec<(String, String)> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter_map(|e| {
            let path = e.path();
            let yaml = matches!(path.extension()?.to_str()?, "yml" | "yaml");
            let code = path.file_stem()?.to_str()?.to_ascii_lowercase();
            let text = std::fs::read_to_string(&path).ok()?;
            yaml.then_some((code, text))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn built_ins_have_exactly_the_known_keys() {
        for (code, text) in BUILT_IN {
            let table = parse(code, text).unwrap();
            let mut keys: Vec<&str> = table.keys().map(String::as_str).collect();
            let mut want: Vec<&str> = Words::KEYS.to_vec();
            keys.sort_unstable();
            want.sort_unstable();
            assert_eq!(keys, want, "locale {code}");
        }
    }

    #[test]
    fn unknown_code_falls_back_to_english() {
        let locales = Locales::load(Path::new("/nonexistent")).unwrap();
        assert!(locales.has("hi"));
        assert!(!locales.has("xx"));
        assert_eq!(locales.get("xx").paused_ok, locales.get("en").paused_ok);
        assert_eq!(locales.codes(), "en, es, hi");
    }

    #[test]
    fn partial_external_file_inherits_english() {
        let dir = std::env::temp_dir().join(format!("rm_loc_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("tr.yml"), "paused_ok: \"Duraklatildi\"\n").unwrap();
        let locales = Locales::load(&dir).unwrap();
        assert_eq!(locales.get("tr").paused_ok, "Duraklatildi");
        assert_eq!(locales.get("tr").resumed_ok, locales.get("en").resumed_ok);
        let _ = std::fs::remove_dir_all(dir);
    }
}
