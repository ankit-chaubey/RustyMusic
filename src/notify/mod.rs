pub mod lang;
pub mod text;

use ferogram::{Client, InputMessage};

#[derive(Clone)]
pub struct Notifier {
    client: Client,
}

impl Notifier {
    pub fn new(client: Client) -> Self {
        Self { client }
    }

    pub async fn say(&self, chat: i64, html: String) {
        let msg = InputMessage::html(html).no_webpage(true);
        if let Err(e) = self.client.send_message(chat, msg).await {
            tracing::warn!(chat, "notify failed: {e}");
        }
    }
}
