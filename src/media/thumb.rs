// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use serde::Deserialize;

const MAX_WIDTH: u32 = 800;

#[derive(Deserialize)]
pub struct Thumb {
    url: Option<String>,
    width: Option<u32>,
}

pub fn best(main: Option<String>, list: &[Thumb]) -> Option<String> {
    let listed = list
        .iter()
        .filter_map(|t| {
            let url = t.url.as_deref()?;
            let width = t.width.unwrap_or(0);
            (is_photo(url) && width <= MAX_WIDTH).then_some((width, url))
        })
        .max_by_key(|(width, _)| *width)
        .map(|(_, url)| url.to_owned());
    listed.or_else(|| main.map(|url| url.replace("/vi_webp/", "/vi/").replace(".webp", ".jpg")))
}

fn is_photo(url: &str) -> bool {
    let path = url.split('?').next().unwrap_or(url).to_ascii_lowercase();
    [".jpg", ".jpeg", ".png"]
        .iter()
        .any(|ext| path.ends_with(ext))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn thumb(url: &str, width: u32) -> Thumb {
        Thumb {
            url: Some(url.into()),
            width: Some(width),
        }
    }

    #[test]
    fn picks_widest_photo_under_the_cap() {
        let list = [
            thumb("http://a/small.jpg", 120),
            thumb("http://a/mid.jpg?x=1", 480),
            thumb("http://a/huge.jpg", 1280),
            thumb("http://a/w.webp", 640),
        ];
        assert_eq!(best(None, &list).as_deref(), Some("http://a/mid.jpg?x=1"));
    }

    #[test]
    fn falls_back_to_a_jpg_version_of_the_main_url() {
        let main = Some("https://i.ytimg.com/vi_webp/ID/maxresdefault.webp".to_owned());
        assert_eq!(
            best(main, &[]).as_deref(),
            Some("https://i.ytimg.com/vi/ID/maxresdefault.jpg")
        );
        assert_eq!(best(None, &[]), None);
    }
}
