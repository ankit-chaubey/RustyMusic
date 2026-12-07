use std::time::{Duration, Instant};

use super::track::Track;

pub const LIMIT: usize = 2;
const GRACE: Duration = Duration::from_secs(2);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Place {
    Now,
    Next,
}

#[derive(Default)]
pub struct Slot {
    pub now: Option<Track>,
    pub next: Option<Track>,
    pub pending: usize,
    pub paused: bool,
    pub started: Option<Instant>,
}

impl Slot {
    pub fn used(&self) -> usize {
        self.now.is_some() as usize + self.next.is_some() as usize + self.pending
    }

    pub fn full(&self) -> bool {
        self.used() >= LIMIT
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

    pub fn advance(&mut self) -> bool {
        self.now = self.next.take();
        self.paused = false;
        self.started = Some(Instant::now());
        self.now.is_some()
    }

    pub fn settled(&self) -> bool {
        self.now.is_some() && self.started.is_some_and(|t| t.elapsed() > GRACE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::media::Fetched;
    use crate::player::track::Kind;

    fn track(name: &str) -> Track {
        let f = Fetched {
            path: format!("/nonexistent/{name}").into(),
            title: name.into(),
            length: None,
            link: None,
        };
        Track::new(f, Kind::Audio, "t".into())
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
}
