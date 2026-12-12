// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use tgcalls::{Event, GroupEvent, ParticipantAction};

use super::Player;
use super::state::{Slot, Step};

pub fn spawn(player: Player) {
    tokio::spawn(async move {
        let mut events = player.calls.events();
        while let Some((chat, event)) = events.next().await {
            let chat = chat.get();
            match event {
                Event::Group(GroupEvent::StreamEnded(..)) => player.ended(chat).await,
                Event::Group(GroupEvent::Left | GroupEvent::Ended) => player.dropped(chat),
                Event::Group(GroupEvent::ParticipantUpdate {
                    action: ParticipantAction::Left,
                    is_self: false,
                    ..
                }) => player.lonely(chat),
                _ => {}
            }
        }
    });
}

impl Player {
    async fn ended(&self, chat: i64) {
        let step = {
            let mut map = self.chats.lock().unwrap();
            map.get_mut(&chat).map_or(Step::Ignore, Slot::step)
        };
        match step {
            Step::Replay => self.replay(chat).await,
            Step::Play => {
                self.begin(chat).await;
                self.refill(chat);
            }
            Step::Wait => self.refill(chat),
            Step::Finish => self.finish(chat).await,
            Step::Ignore => {}
        }
    }

    fn dropped(&self, chat: i64) {
        if self.chats.lock().unwrap().remove(&chat).is_some() {
            tracing::info!(chat, "removed from call, queue cleared");
        }
    }
}
