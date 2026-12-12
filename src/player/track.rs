// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::time::Duration;

use crate::media::Fetched;
use crate::media::stream::Probe;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Audio,
    Video,
}

#[derive(Clone)]
pub struct Brief {
    pub title: String,
    pub kind: Kind,
    pub by: String,
    pub length: Option<Duration>,
    pub link: Option<String>,
    pub live: bool,
    pub thumb: Option<String>,
}

#[derive(Clone)]
pub struct Stream {
    pub page: String,
    pub copy: bool,
}

pub struct Track {
    pub src: String,
    pub temp: bool,
    pub stream: Option<Stream>,
    pub info: Brief,
}

impl Track {
    pub fn new(f: Fetched, kind: Kind, by: String) -> Self {
        let info = Brief {
            title: f.title,
            kind,
            by,
            length: f.length,
            link: f.link,
            live: false,
            thumb: f.thumb,
        };
        Self {
            src: f.path.to_string_lossy().into_owned(),
            temp: true,
            stream: None,
            info,
        }
    }

    pub fn live(src: String, link: String, title: String, by: String) -> Self {
        let info = Brief {
            title,
            kind: Kind::Audio,
            by,
            length: None,
            link: Some(link),
            live: true,
            thumb: None,
        };
        Self {
            src,
            temp: false,
            stream: None,
            info,
        }
    }

    pub fn streamed(p: Probe, by: String) -> Self {
        let info = Brief {
            title: p.title,
            kind: Kind::Audio,
            by,
            length: p.length,
            link: Some(p.page.clone()),
            live: false,
            thumb: p.thumb,
        };
        let stream = Stream {
            page: p.page.clone(),
            copy: p.copy,
        };
        Self {
            src: p.page,
            temp: false,
            stream: Some(stream),
            info,
        }
    }
}

impl Drop for Track {
    fn drop(&mut self) {
        if self.temp {
            let _ = std::fs::remove_file(&self.src);
        }
    }
}
