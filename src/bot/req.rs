// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use ferogram::update::IncomingMessage;

use super::Ctx;
use super::say::Say;
use crate::notify::lang::Words;

pub struct Req<'a> {
    pub ctx: &'a Ctx,
    pub msg: &'a IncomingMessage,
    pub say: Say,
    pub chat: i64,
    pub arg: &'a str,
}

impl Req<'_> {
    pub fn w(&self) -> &'static Words {
        self.ctx.words(self.chat)
    }

    pub fn prefix(&self) -> String {
        self.ctx.cfg.prefixes[0].to_string()
    }
}
