use super::Player;
use super::state::Entry;
use crate::media::get;
use crate::notify::text;

impl Player {
    pub fn add(&self, chat: i64, entries: Vec<Entry>) -> usize {
        let count = entries.len();
        self.chats
            .lock()
            .unwrap()
            .entry(chat)
            .or_default()
            .backlog
            .extend(entries);
        self.refill(chat);
        count
    }

    pub fn shuffle(&self, chat: i64) -> Option<usize> {
        let mut map = self.chats.lock().unwrap();
        let slot = map.get_mut(&chat).filter(|s| !s.backlog.is_empty())?;
        fastrand::shuffle(slot.backlog.make_contiguous());
        Some(slot.backlog.len())
    }

    pub(super) fn refill(&self, chat: i64) {
        let player = self.clone();
        tokio::spawn(async move { player.pull(chat).await });
    }

    async fn pull(&self, chat: i64) {
        while let Some(ticket) = self.reserve(chat) {
            let Some(entry) = self.take(chat) else { break };
            match get::track(&self.cfg, &entry.query, entry.kind, entry.by).await {
                Ok(track) => {
                    tracing::info!(chat, title = %track.info.title, "playlist song ready");
                    ticket.fill(track).await;
                }
                Err(e) => {
                    tracing::warn!(chat, "playlist song failed: {e:#}");
                    self.notify
                        .say(chat, text::failed(self.words(chat), &e))
                        .await;
                }
            }
        }
        if self.drained(chat) {
            self.finish(chat).await;
        }
    }

    fn take(&self, chat: i64) -> Option<Entry> {
        self.chats
            .lock()
            .unwrap()
            .get_mut(&chat)?
            .backlog
            .pop_front()
    }

    fn drained(&self, chat: i64) -> bool {
        let map = self.chats.lock().unwrap();
        map.get(&chat).is_some_and(|s| s.now.is_none() && !s.busy())
    }
}
