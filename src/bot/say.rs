use ferogram::tl::enums::Peer;
use ferogram::update::IncomingMessage;
use ferogram::{Client, InputMessage};

#[derive(Clone)]
pub struct Say {
    client: Client,
    peer: Peer,
    to: i32,
}

impl Say {
    pub fn new(client: &Client, msg: &IncomingMessage) -> Option<Self> {
        Some(Self {
            client: client.clone(),
            peer: msg.peer_id()?.clone(),
            to: msg.id(),
        })
    }

    pub async fn send(&self, html: impl AsRef<str>) -> Option<IncomingMessage> {
        let msg = InputMessage::html(html)
            .reply_to(Some(self.to))
            .no_webpage(true);
        match self.client.send_message(self.peer.clone(), msg).await {
            Ok(sent) => Some(sent),
            Err(e) => {
                tracing::warn!("reply failed: {e}");
                None
            }
        }
    }

    pub async fn text(&self, html: impl AsRef<str>) {
        self.send(html).await;
    }

    pub async fn edit(&self, at: Option<IncomingMessage>, html: impl AsRef<str>) {
        let Some(at) = at else {
            return self.text(html).await;
        };
        let msg = InputMessage::html(html).no_webpage(true);
        if let Err(e) = self
            .client
            .edit_message(self.peer.clone(), at.id(), msg)
            .await
        {
            tracing::warn!("edit failed: {e}");
        }
    }

    pub async fn wipe(&self, at: Option<IncomingMessage>) {
        if let Some(at) = at {
            let _ = at.delete_with(&self.client).await;
        }
    }
}
