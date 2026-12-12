// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use ferogram::tl::enums::Peer;

use super::Player;

impl Player {
    pub(super) fn lonely(&self, chat: i64) {
        {
            let mut map = self.chats.lock().unwrap();
            let Some(slot) = map.get_mut(&chat).filter(|s| !s.watching) else {
                return;
            };
            slot.watching = true;
        }
        let player = self.clone();
        tokio::spawn(async move {
            if player.alone(chat).await {
                tokio::time::sleep(player.cfg.alone).await;
                if player.alone(chat).await && player.exists(chat) {
                    player.end(chat).await;
                    tracing::info!(chat, "nobody listening, left call");
                    player
                        .notify
                        .say(chat, player.words(chat).alone_left.to_owned())
                        .await;
                }
            }
            player.unwatch(chat);
        });
    }

    async fn alone(&self, chat: i64) -> bool {
        match self.calls.get_participants(chat).await {
            Ok(list) => !list.iter().any(|p| !p.left && !self.is_me(&p.peer)),
            Err(_) => false,
        }
    }

    fn is_me(&self, peer: &Peer) -> bool {
        matches!(peer, Peer::User(u) if u.user_id == self.me)
    }

    fn exists(&self, chat: i64) -> bool {
        self.chats.lock().unwrap().contains_key(&chat)
    }

    fn unwatch(&self, chat: i64) {
        if let Some(slot) = self.chats.lock().unwrap().get_mut(&chat) {
            slot.watching = false;
        }
    }
}
