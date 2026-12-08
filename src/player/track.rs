use std::time::Duration;

use crate::media::Fetched;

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
}

pub struct Track {
    pub src: String,
    pub temp: bool,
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
        };
        Self {
            src: f.path.to_string_lossy().into_owned(),
            temp: true,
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
        };
        Self {
            src,
            temp: false,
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
