use std::path::PathBuf;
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
}

pub struct Track {
    pub path: PathBuf,
    pub info: Brief,
}

impl Track {
    pub fn new(f: Fetched, kind: Kind, by: String) -> Self {
        Self {
            path: f.path,
            info: Brief {
                title: f.title,
                kind,
                by,
                length: f.length,
                link: f.link,
            },
        }
    }
}

impl Drop for Track {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}
