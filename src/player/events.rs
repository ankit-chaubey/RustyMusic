use tgcalls::{Event, GroupEvent};

use super::Player;

enum Step {
    Ignore,
    Play,
    Finish,
}

pub fn spawn(player: Player) {
    tokio::spawn(async move {
        let mut events = player.calls.events();
        while let Some((chat, event)) = events.next().await {
            let chat = chat.get();
            match event {
                Event::Group(GroupEvent::StreamEnded(..)) => player.ended(chat).await,
                Event::Group(GroupEvent::Left | GroupEvent::Ended) => player.dropped(chat),
                _ => {}
            }
        }
    });
}

impl Player {
    async fn ended(&self, chat: i64) {
        let step = {
            let mut map = self.chats.lock().unwrap();
            match map.get_mut(&chat) {
                Some(slot) if slot.settled() => match slot.advance() {
                    true => Step::Play,
                    false => Step::Finish,
                },
                _ => Step::Ignore,
            }
        };
        match step {
            Step::Play => self.begin(chat).await,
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
