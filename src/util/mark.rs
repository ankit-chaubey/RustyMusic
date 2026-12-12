// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

const MARK: char = '\u{200b}';

pub fn mark(html: impl AsRef<str>) -> String {
    format!("{MARK}{}", html.as_ref())
}

#[cfg(test)]
mod tests {
    use super::mark;
    use crate::bot::parse_for_tests as parse;

    #[test]
    fn marked_text_is_never_a_command() {
        assert!(parse(".play x").is_some());
        assert!(parse(&mark(".play x")).is_none());
        assert!(parse(&mark("/help\n.play name")).is_none());
    }
}
