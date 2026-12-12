// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::lang::{Words, fill};
use crate::media::lyrics::Lyrics;
use crate::player::track::{Brief, Kind};
use crate::player::{LIMIT, Reason, Status};
use crate::util::time::clock;

const LYRICS_CAP: usize = 3500;
const BAR: usize = 16;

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

fn kind(w: &Words, b: &Brief) -> &'static str {
    match (b.live, b.kind) {
        (true, _) => w.live,
        (_, Kind::Audio) => w.audio,
        (_, Kind::Video) => w.video,
    }
}

fn length(b: &Brief) -> String {
    b.length.map_or_else(|| "-".into(), clock)
}

pub fn playing(w: &Words, b: &Brief) -> String {
    format!(
        "{} ({})\n{}\n{}: {}\n{}: {}",
        w.now,
        kind(w, b),
        title(b),
        w.length,
        length(b),
        w.by,
        esc(&b.by)
    )
}

pub fn queued(w: &Words, b: &Brief) -> String {
    format!(
        "{} ({})\n{}\n{}: {}",
        w.queued,
        kind(w, b),
        title(b),
        w.length,
        length(b)
    )
}

pub fn status(w: &Words, s: &Status) -> String {
    let state = if s.paused { w.paused } else { w.playing };
    let next = s.next.as_ref().map_or_else(|| w.nothing.to_owned(), title);
    let used = (1 + s.next.is_some() as usize).to_string();
    let mut out = format!(
        "{state} ({})\n{}\n{} / {}\n{}: {next}\n{}",
        kind(w, &s.now),
        title(&s.now),
        clock(s.elapsed),
        length(&s.now),
        w.next,
        fill(w.queue_size, &[&used, &LIMIT.to_string()]),
    );
    if s.backlog > 0 {
        out += &format!("\n{}", fill(w.backlog, &[&s.backlog.to_string()]));
    }
    if s.looping {
        out += &format!("\n{}", w.looping);
    }
    out
}

pub fn position(w: &Words, s: &Status) -> String {
    let bar = match s.now.length {
        Some(total) if !total.is_zero() => {
            let done = (s.elapsed.as_secs_f64() / total.as_secs_f64()).clamp(0.0, 1.0);
            let filled = (done * BAR as f64).round() as usize;
            format!("[{}{}]", "=".repeat(filled), "-".repeat(BAR - filled))
        }
        _ => String::new(),
    };
    format!(
        "{}\n{} / {}\n{bar}",
        title(&s.now),
        clock(s.elapsed),
        length(&s.now)
    )
    .trim_end()
    .to_owned()
        + &if s.paused {
            format!("\n{}", w.paused)
        } else {
            String::new()
        }
}

pub fn idle(w: &Words) -> String {
    fill(w.idle, &[&LIMIT.to_string()])
}

pub fn full(w: &Words) -> String {
    fill(w.full, &[&LIMIT.to_string()])
}

pub fn failed(w: &Words, e: &anyhow::Error) -> String {
    format!("{}: {}", w.failed, esc(&format!("{e:#}")))
}

pub fn usage(w: &Words, p: char) -> String {
    fill(w.usage, &[&p.to_string()])
}

pub fn help(w: &Words, p: char) -> String {
    fill(w.help, &[&p.to_string()])
}

pub fn reason(w: &Words, r: &Reason) -> String {
    match r {
        Reason::Idle => w.nothing_playing.into(),
        Reason::NotPaused => w.not_paused.into(),
        Reason::AlreadyPaused => w.already_paused.into(),
        Reason::Live => w.live_seek.into(),
        Reason::BadTime => w.bad_time.into(),
        Reason::BadVolume => w.bad_volume.into(),
        Reason::Empty => w.remove_none.into(),
        Reason::Call(msg) => format!("{}: {}", w.failed, esc(msg)),
    }
}

pub fn lyrics(l: &Lyrics) -> String {
    let mut body = String::new();
    for line in l.text.lines() {
        if body.len() + line.len() > LYRICS_CAP {
            body.push_str("...");
            break;
        }
        body.push_str(line);
        body.push('\n');
    }
    format!(
        "<b>{} - {}</b>\n\n{}",
        esc(&l.artist),
        esc(&l.title),
        esc(body.trim_end())
    )
}
