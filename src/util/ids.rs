// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use ferogram::tl::enums::Peer;
use ferogram::update::IncomingMessage;

const CHANNEL_BASE: i64 = 1_000_000_000_000;

pub fn channel(peer: &Peer) -> Option<i64> {
    match peer {
        Peer::Channel(c) => Some(-(CHANNEL_BASE + c.channel_id)),
        _ => None,
    }
}

pub fn supergroup(msg: &IncomingMessage) -> Option<i64> {
    channel(msg.peer_id()?)
}

pub async fn who(msg: &IncomingMessage) -> String {
    match msg.sender_user().await {
        Ok(Some(user)) => user.full_name(),
        _ => "unknown".into(),
    }
}
