// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

pub fn video_id(url: &str) -> Option<String> {
    let rest = url.split("://").nth(1)?;
    let (host, path) = rest.split_once('/')?;
    let host = host
        .trim_start_matches("www.")
        .trim_start_matches("m.")
        .trim_start_matches("music.");
    let id = match host {
        "youtu.be" => path.split(['?', '&', '/']).next()?,
        "youtube.com" => match (path.strip_prefix("watch?"), path.strip_prefix("shorts/")) {
            (Some(query), _) => query.split('&').find_map(|kv| kv.strip_prefix("v="))?,
            (_, Some(short)) => short.split(['?', '&', '/']).next()?,
            _ => return None,
        },
        _ => return None,
    };
    let valid = id.len() == 11
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'));
    valid.then(|| id.to_owned())
}

pub fn mix_url(id: &str) -> String {
    format!("https://www.youtube.com/watch?v={id}&list=RD{id}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_ids_from_common_links() {
        let id = Some("dQw4w9WgXcQ".to_owned());
        assert_eq!(
            video_id("https://www.youtube.com/watch?v=dQw4w9WgXcQ&t=5"),
            id
        );
        assert_eq!(
            video_id("https://music.youtube.com/watch?list=x&v=dQw4w9WgXcQ"),
            id
        );
        assert_eq!(video_id("https://youtu.be/dQw4w9WgXcQ?si=abc"), id);
        assert_eq!(video_id("https://m.youtube.com/shorts/dQw4w9WgXcQ"), id);
    }

    #[test]
    fn rejects_other_links() {
        assert_eq!(video_id("https://example.com/watch?v=dQw4w9WgXcQ"), None);
        assert_eq!(video_id("https://www.youtube.com/playlist?list=PL1"), None);
        assert_eq!(video_id("https://youtu.be/short"), None);
        assert_eq!(video_id("not a link"), None);
    }

    #[test]
    fn builds_the_mix_link() {
        assert_eq!(
            mix_url("abcdefghijk"),
            "https://www.youtube.com/watch?v=abcdefghijk&list=RDabcdefghijk"
        );
    }
}
