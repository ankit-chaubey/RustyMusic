use ferogram::tl::enums::Peer;
use ferogram::update::IncomingMessage;

const CHANNEL_BASE: i64 = 1_000_000_000_000;

pub fn supergroup(msg: &IncomingMessage) -> Option<i64> {
    match msg.peer_id()? {
        Peer::Channel(c) => Some(-(CHANNEL_BASE + c.channel_id)),
        _ => None,
    }
}

pub async fn who(msg: &IncomingMessage) -> String {
    match msg.sender_user().await {
        Ok(Some(user)) => user.full_name(),
        _ => "unknown".into(),
    }
}
