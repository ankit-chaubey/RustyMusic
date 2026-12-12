// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

pub struct Cmd<'a> {
    pub name: String,
    pub arg: &'a str,
}

pub fn parse<'a>(text: &'a str, prefixes: &[char]) -> Option<Cmd<'a>> {
    let rest = text.trim_start().strip_prefix(|c| prefixes.contains(&c))?;
    let (head, arg) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
    let name = head.split('@').next()?.to_ascii_lowercase();
    (!name.is_empty()).then(|| Cmd {
        name,
        arg: arg.trim(),
    })
}

#[cfg(test)]
mod tests {
    use super::parse;

    #[test]
    fn splits_name_and_arg() {
        let cmd = parse(".play  some song ", &['.']).unwrap();
        assert_eq!((cmd.name.as_str(), cmd.arg), ("play", "some song"));
    }

    #[test]
    fn strips_bot_suffix_and_case() {
        let cmd = parse("/Skip@rustymusic_bot", &['/']).unwrap();
        assert_eq!((cmd.name.as_str(), cmd.arg), ("skip", ""));
    }

    #[test]
    fn rejects_other_prefixes_and_bare_prefix() {
        assert!(parse("!play x", &['.']).is_none());
        assert!(parse(".", &['.']).is_none());
        assert!(parse("play", &['.']).is_none());
    }
}
