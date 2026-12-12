// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use ferogram::Client;

const TTL: Duration = Duration::from_secs(60);

#[derive(Default)]
pub struct Admins {
    seen: Mutex<HashMap<(i64, i64), (Instant, bool)>>,
}

impl Admins {
    pub async fn check(&self, client: &Client, chat: i64, user: i64) -> bool {
        let cached = self.seen.lock().unwrap().get(&(chat, user)).copied();
        if let Some((_, yes)) = cached.filter(|(at, _)| at.elapsed() < TTL) {
            return yes;
        }
        let yes = client
            .get_permissions(chat, user)
            .await
            .map(|p| p.is_admin || p.is_creator)
            .unwrap_or(false);
        self.seen
            .lock()
            .unwrap()
            .insert((chat, user), (Instant::now(), yes));
        yes
    }
}
