use ferogram::update::IncomingMessage;

use crate::config::Config;

pub fn allowed(cfg: &Config, msg: &IncomingMessage) -> bool {
    msg.outgoing()
        || cfg.public
        || msg
            .sender_user_id()
            .is_some_and(|id| cfg.sudo.contains(&id))
}
