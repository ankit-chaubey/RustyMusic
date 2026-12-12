// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::path::PathBuf;
use std::str::FromStr;

use anyhow::{Result, anyhow};

pub fn get(key: &str) -> Option<String> {
    std::env::var(key)
        .ok()
        .map(|v| v.trim().to_owned())
        .filter(|v| !v.is_empty())
}

pub fn need(key: &str) -> Result<String> {
    get(key).ok_or_else(|| anyhow!("{key} is not set"))
}

pub fn parse<T: FromStr>(key: &str, default: T) -> T {
    get(key).and_then(|v| v.parse().ok()).unwrap_or(default)
}

pub fn flag(key: &str, default: bool) -> bool {
    get(key).map_or(default, |v| {
        matches!(v.to_ascii_lowercase().as_str(), "1" | "true" | "yes" | "on")
    })
}

pub fn path(key: &str, default: &str) -> PathBuf {
    get(key).unwrap_or_else(|| default.into()).into()
}

pub fn ids(key: &str) -> Vec<i64> {
    get(key)
        .map(|v| {
            v.split(|c: char| c == ',' || c.is_whitespace())
                .filter_map(|s| s.parse().ok())
                .collect()
        })
        .unwrap_or_default()
}
