// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

mod locales;

pub use locales::Locales;

pub fn fill(template: &str, args: &[&str]) -> String {
    args.iter()
        .enumerate()
        .fold(template.to_owned(), |out, (i, a)| {
            out.replace(&format!("{{{i}}}"), a)
        })
}

macro_rules! words {
    ($($field:ident),* $(,)?) => {
        pub struct Words {
            $(pub $field: &'static str),*
        }

        impl Words {
            #[cfg(test)]
            pub const KEYS: &'static [&'static str] = &[$(stringify!($field)),*];

            fn build(table: &std::collections::HashMap<String, String>) -> anyhow::Result<Self> {
                Ok(Self {
                    $($field: leak(table.get(stringify!($field)).ok_or_else(|| {
                        anyhow::anyhow!("missing locale key {}", stringify!($field))
                    })?)),*
                })
            }
        }
    };
}

fn leak(text: &str) -> &'static str {
    Box::leak(text.to_owned().into_boxed_str())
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
    auth_added,
    auth_removed,
    auth_empty,
    auth_list,
    auth_usage,
    joined,
    join_failed,
    removed,
    remove_none,
    replayed,
    active,
    autoplay,
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fills_numbered_slots() {
        assert_eq!(fill("{0}/{1} {0}", &["a", "b"]), "a/b a");
    }
}
