// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use tgcalls::TgCallsError;

#[derive(Debug)]
pub enum Reason {
    Idle,
    NotPaused,
    AlreadyPaused,
    Live,
    BadTime,
    BadVolume,
    Empty,
    Call(String),
}

impl From<TgCallsError> for Reason {
    fn from(e: TgCallsError) -> Self {
        Self::Call(e.to_string())
    }
}
