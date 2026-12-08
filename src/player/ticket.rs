use super::Player;
use super::state::Place;
use super::track::Track;

pub struct Ticket {
    player: Player,
    chat: i64,
    armed: bool,
}

impl Ticket {
    pub(super) fn new(player: Player, chat: i64) -> Self {
        Self {
            player,
            chat,
            armed: true,
        }
    }

    pub async fn fill(mut self, track: Track) -> Place {
        self.armed = false;
        let place = {
            let mut map = self.player.chats.lock().unwrap();
            let slot = map.entry(self.chat).or_default();
            slot.pending = slot.pending.saturating_sub(1);
            slot.put(track)
        };
        if place == Place::Now {
            self.player.begin(self.chat).await;
        }
        place
    }
}

impl Drop for Ticket {
    fn drop(&mut self) {
        if !self.armed {
            return;
        }
        let mut map = self.player.chats.lock().unwrap();
        if let Some(slot) = map.get_mut(&self.chat) {
            slot.pending = slot.pending.saturating_sub(1);
            if slot.used() == 0 && slot.backlog.is_empty() {
                map.remove(&self.chat);
            }
        }
    }
}
