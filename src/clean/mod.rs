// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use ferogram::{Client, tl};

use crate::settings::Settings;

const TICK: Duration = Duration::from_secs(5);
const BATCH: usize = 100;
const CHANNEL_BASE: i64 = 1_000_000_000_000;

#[derive(Default)]
struct Queue {
    due: VecDeque<(Instant, i64, i32)>,
    held: HashMap<i64, i32>,
}

pub struct Cleaner {
    client: Client,
    settings: Arc<Settings>,
    delay: Duration,
    queue: Mutex<Queue>,
}

impl Cleaner {
    pub fn new(client: Client, settings: Arc<Settings>, delay: Duration) -> Arc<Self> {
        let cleaner = Arc::new(Self {
            client,
            settings,
            delay,
            queue: Mutex::default(),
        });
        tokio::spawn(sweep(cleaner.clone()));
        cleaner
    }

    pub fn track(&self, chat: i64, id: i32) {
        if self.settings.get(chat).clean {
            let due = Instant::now() + self.delay;
            self.queue.lock().unwrap().due.push_back((due, chat, id));
        }
    }

    pub fn hold(&self, chat: i64, id: i32) {
        if !self.settings.get(chat).clean {
            return;
        }
        let mut queue = self.queue.lock().unwrap();
        if let Some(old) = queue.held.insert(chat, id) {
            queue
                .due
                .push_back((Instant::now() + self.delay, chat, old));
        }
    }

    pub fn release(&self, chat: i64) {
        let mut queue = self.queue.lock().unwrap();
        if let Some(id) = queue.held.remove(&chat) {
            queue.due.push_back((Instant::now() + self.delay, chat, id));
        }
    }

    fn take_due(&self) -> HashMap<i64, Vec<i32>> {
        let mut queue = self.queue.lock().unwrap();
        let mut out: HashMap<i64, Vec<i32>> = HashMap::new();
        while queue
            .due
            .front()
            .is_some_and(|(at, ..)| *at <= Instant::now())
        {
            if let Some((_, chat, id)) = queue.due.pop_front() {
                out.entry(chat).or_default().push(id);
            }
        }
        out
    }

    async fn delete(&self, chat: i64, ids: &[i32]) {
        let peer = tl::enums::Peer::Channel(tl::types::PeerChannel {
            channel_id: -chat - CHANNEL_BASE,
        });
        let Ok(tl::enums::InputPeer::Channel(c)) = self.client.resolve_to_input_peer(&peer).await
        else {
            return;
        };
        let req = tl::functions::channels::DeleteMessages {
            channel: tl::enums::InputChannel::InputChannel(tl::types::InputChannel {
                channel_id: c.channel_id,
                access_hash: c.access_hash,
            }),
            id: ids.to_vec(),
        };
        if let Err(e) = self.client.invoke(&req).await {
            tracing::debug!(chat, "clean failed: {e}");
        }
    }
}

async fn sweep(cleaner: Arc<Cleaner>) {
    loop {
        tokio::time::sleep(TICK).await;
        for (chat, ids) in cleaner.take_due() {
            for part in ids.chunks(BATCH) {
                cleaner.delete(chat, part).await;
            }
        }
    }
}
