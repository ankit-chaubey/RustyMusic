use crate::player::track::{Brief, Kind};
use crate::player::{LIMIT, Status};
use crate::util::time::clock;

pub fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn title(b: &Brief) -> String {
    match &b.link {
        Some(link) => format!(
            "<a href=\"{}\">{}</a>",
            esc(&link.replace('"', "%22")),
            esc(&b.title)
        ),
        None => format!("<b>{}</b>", esc(&b.title)),
    }
}

fn kind(b: &Brief) -> &'static str {
    match b.kind {
        Kind::Audio => "audio",
        Kind::Video => "video",
    }
}

fn length(b: &Brief) -> String {
    b.length.map_or_else(|| "unknown".into(), clock)
}

pub fn playing(b: &Brief) -> String {
    format!(
        "Now playing ({})\n{}\nLength: {}\nRequested by: {}",
        kind(b),
        title(b),
        length(b),
        esc(&b.by)
    )
}

pub fn queued(b: &Brief) -> String {
    format!(
        "Queued next ({})\n{}\nLength: {}",
        kind(b),
        title(b),
        length(b)
    )
}

pub fn status(s: &Status) -> String {
    let state = if s.paused { "Paused" } else { "Playing" };
    let total = s.now.length.map_or_else(|| "?".into(), clock);
    let next = s.next.as_ref().map_or_else(|| "nothing".into(), title);
    let used = 1 + s.next.is_some() as usize;
    format!(
        "{state} ({})\n{}\n{} / {total}\nNext: {next}\nQueue: {used}/{LIMIT}",
        kind(&s.now),
        title(&s.now),
        clock(s.elapsed),
    )
}

pub fn idle() -> String {
    format!("Queue is empty (0/{LIMIT})")
}

pub fn full() -> String {
    format!("Queue is full ({LIMIT}/{LIMIT}). Wait for the current song or skip it.")
}

pub fn fetching() -> String {
    "Downloading...".into()
}

pub fn done() -> String {
    "Queue finished, left the voice chat.".into()
}

pub fn failed(e: &anyhow::Error) -> String {
    format!("Failed: {}", esc(&format!("{e:#}")))
}

pub fn usage(p: char) -> String {
    format!("Reply to an audio or video file, or send a name or link: {p}play song name")
}

pub fn groups_only() -> String {
    "Voice chats work in supergroups and channels only.".into()
}

pub fn help(p: char) -> String {
    format!(
        "{p}play name, link or reply to a file\n{p}vplay same, with video\n{p}pause\n{p}resume\n{p}skip\n{p}stop\n{p}queue\n{p}ping"
    )
}
