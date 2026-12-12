// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use tgcalls::{AudioQuality, VideoQuality};

use super::env;

#[derive(Clone, Copy)]
pub struct Quality {
    pub audio: AudioQuality,
    pub video: VideoQuality,
    pub height: u32,
}

impl Quality {
    pub fn load() -> Self {
        let audio = match env::get("AUDIO_QUALITY").as_deref() {
            Some("low") => AudioQuality::LOW,
            Some("medium") => AudioQuality::MEDIUM,
            Some("studio") => AudioQuality::STUDIO,
            Some("master") => AudioQuality::MASTER,
            _ => AudioQuality::HIGH,
        };
        let (video, height) = match env::parse("VIDEO_QUALITY", 720u32) {
            0..=360 => (VideoQuality::SD_360, 360),
            361..=480 => (VideoQuality::SD_480, 480),
            481..=720 => (VideoQuality::HD_720, 720),
            _ => (VideoQuality::FHD_1080, 1080),
        };
        Self {
            audio,
            video,
            height,
        }
    }
}
