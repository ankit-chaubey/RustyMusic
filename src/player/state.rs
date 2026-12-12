// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use super::track::{Kind, Track};

pub const LIMIT: usize = 2;
const PLAYED: usize = 30;
const GRACE: Duration = Duration::from_secs(2);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Place {
    Now,
    Next,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Step {
    Ignore,
    Replay,
    Play,
    Wait,
    Finish,
}

pub struct Entry {
    pub query: String,
    pub kind: Kind,
    pub by: String,
}

#[derive(Default)]
pub struct Slot {
    pub now: Option<Track>,
    pub next: Option<Track>,
    pub pending: usize,
    pub paused: bool,
    pub looping: bool,
    pub watching: bool,
    pub started: Option<Instant>,
    pub base: Duration,
    pub backlog: VecDeque<Entry>,
    pub played: VecDeque<String>,
}

impl Slot {
    pub fn used(&self) -> usize {
        self.now.is_some() as usize + self.next.is_some() as usize + self.pending
    }

    pub fn full(&self) -> bool {
        self.used() >= LIMIT
    }

    pub fn remember(&mut self, id: String) {
        if self.played.len() >= PLAYED {
            self.played.pop_front();
        }
        self.played.push_back(id);
    }

    pub fn busy(&self) -> bool {
        self.pending > 0 || !self.backlog.is_empty()
    }

    pub fn put(&mut self, track: Track) -> Place {
        match self.now {
            None => {
                self.now = Some(track);
                Place::Now
            }
            Some(_) => {
                self.next = Some(track);
                Place::Next
            }
        }
    }

    pub fn replace(&mut self, track: Track) -> Place {
        self.now = Some(track);
        self.paused = false;
        self.base = Duration::ZERO;
        self.started = Some(Instant::now());
        Place::Now
    }

    pub fn advance(&mut self) -> bool {
        self.now = self.next.take();
        self.paused = false;
        self.started = Some(Instant::now());
        self.now.is_some()
    }

    pub fn settled(&self) -> bool {
        self.now.is_some() && self.started.is_some_and(|t| t.elapsed() > GRACE)
    }

    pub fn step(&mut self) -> Step {
        if !self.settled() {
            return Step::Ignore;
        }
        if self.looping {
            self.started = Some(Instant::now());
            return Step::Replay;
        }
        match (self.advance(), self.busy()) {
            (true, _) => Step::Play,
            (false, true) => Step::Wait,
            (false, false) => Step::Finish,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::media::Fetched;

    fn track(name: &str) -> Track {
        let f = Fetched {
            path: format!("/nonexistent/{name}").into(),
            title: name.into(),
            length: None,
            link: None,
            thumb: None,
        };
        Track::new(f, Kind::Audio, "t".into())
    }

    fn entry() -> Entry {
        Entry {
            query: "q".into(),
            kind: Kind::Audio,
            by: "t".into(),
        }
    }

    fn aged(mut slot: Slot) -> Slot {
        slot.started = Instant::now().checked_sub(Duration::from_secs(5));
        slot
    }

    #[test]
    fn pending_counts_toward_the_limit() {
        let mut slot = Slot {
            pending: 2,
            ..Slot::default()
        };
        assert!(slot.full());
        slot.pending = 1;
        assert!(!slot.full());
        slot.pending = 0;
        assert_eq!(slot.put(track("a")), Place::Now);
        assert!(!slot.full());
        slot.pending = 1;
        assert!(slot.full());
        slot.pending = 0;
        assert_eq!(slot.put(track("b")), Place::Next);
        assert!(slot.full());
    }

    #[test]
    fn advance_moves_next_up_and_ends_empty() {
        let mut slot = Slot::default();
        slot.put(track("a"));
        slot.put(track("b"));
        assert!(slot.advance());
        assert_eq!(slot.now.as_ref().unwrap().info.title, "b");
        assert!(!slot.advance());
        assert!(slot.now.is_none());
    }

    #[test]
    fn step_ignores_fresh_streams() {
        let mut slot = Slot::default();
        slot.put(track("a"));
        slot.started = Some(Instant::now());
        assert_eq!(slot.step(), Step::Ignore);
    }

    #[test]
    fn step_replays_when_looping() {
        let mut slot = Slot::default();
        slot.put(track("a"));
        slot.looping = true;
        let mut slot = aged(slot);
        assert_eq!(slot.step(), Step::Replay);
        assert_eq!(slot.now.as_ref().unwrap().info.title, "a");
    }

    #[test]
    fn step_plays_next_then_waits_then_finishes() {
        let mut slot = Slot::default();
        slot.put(track("a"));
        slot.put(track("b"));
        let mut slot = aged(slot);
        assert_eq!(slot.step(), Step::Play);
        slot.backlog.push_back(entry());
        let mut slot = aged(slot);
        assert_eq!(slot.step(), Step::Wait);
        slot.backlog.clear();
        slot.put(track("c"));
        let mut slot = aged(slot);
        assert_eq!(slot.step(), Step::Finish);
    }
}
