mod en;
mod es;
mod hi;

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    #[default]
    En,
    Hi,
    Es,
}

impl Lang {
    pub fn parse(code: &str) -> Option<Self> {
        match code.trim().to_ascii_lowercase().as_str() {
            "en" => Some(Self::En),
            "hi" => Some(Self::Hi),
            "es" => Some(Self::Es),
            _ => None,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Hi => "hi",
            Self::Es => "es",
        }
    }

    pub fn words(self) -> &'static Words {
        match self {
            Self::En => &en::WORDS,
            Self::Hi => &hi::WORDS,
            Self::Es => &es::WORDS,
        }
    }
}

pub fn fill(template: &str, args: &[&str]) -> String {
    args.iter()
        .enumerate()
        .fold(template.to_owned(), |out, (i, a)| {
            out.replace(&format!("{{{i}}}"), a)
        })
}

macro_rules! words {
    ($($field:ident),* $(,)?) => {
        pub struct Words { $(pub $field: &'static str),* }
    };
}

words!(
    audio,
    video,
    live,
    now,
    queued,
    length,
    by,
    playing,
    paused,
    next,
    nothing,
    queue_size,
    backlog,
    looping,
    idle,
    full,
    fetching,
    done,
    failed,
    usage,
    groups_only,
    help,
    paused_ok,
    resumed_ok,
    skipped,
    skipped_last,
    nothing_playing,
    stopped,
    not_paused,
    already_paused,
    loop_on,
    loop_off,
    shuffled,
    shuffle_none,
    seeked,
    live_seek,
    bad_time,
    volume_ok,
    bad_volume,
    lyrics_usage,
    lyrics_none,
    search_pick,
    search_none,
    bot_only,
    playlist_added,
    playlist_usage,
    playlist_none,
    admins_only,
    saved,
    settings,
    on,
    off,
    bad_lang,
    picked,
    expired,
    alone_left,
    radio_usage,
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fills_numbered_slots() {
        assert_eq!(fill("{0}/{1} {0}", &["a", "b"]), "a/b a");
    }

    #[test]
    fn parses_codes() {
        assert_eq!(Lang::parse(" HI "), Some(Lang::Hi));
        assert_eq!(Lang::parse("xx"), None);
        assert_eq!(Lang::Es.code(), "es");
    }
}
