// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::time::Duration;

pub fn clock(d: Duration) -> String {
    let s = d.as_secs();
    match s >= 3600 {
        true => format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60),
        false => format!("{}:{:02}", s / 60, s % 60),
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Jump {
    To(Duration),
    By(i64),
}

pub fn jump(text: &str) -> Option<Jump> {
    let text = text.trim();
    let (sign, rest) = match text.chars().next()? {
        '+' => (1, &text[1..]),
        '-' => (-1, &text[1..]),
        _ => (0, text),
    };
    let secs = stamp(rest)?;
    Some(match sign {
        0 => Jump::To(Duration::from_secs(secs)),
        n => Jump::By(n * secs as i64),
    })
}

fn stamp(text: &str) -> Option<u64> {
    text.split(':')
        .try_fold(0u64, |acc, part| Some(acc * 60 + part.parse::<u64>().ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_absolute_and_relative() {
        assert_eq!(jump("1:30"), Some(Jump::To(Duration::from_secs(90))));
        assert_eq!(jump("90"), Some(Jump::To(Duration::from_secs(90))));
        assert_eq!(jump("1:02:03"), Some(Jump::To(Duration::from_secs(3723))));
        assert_eq!(jump("+30"), Some(Jump::By(30)));
        assert_eq!(jump("-15"), Some(Jump::By(-15)));
    }

    #[test]
    fn rejects_garbage() {
        assert_eq!(jump(""), None);
        assert_eq!(jump("abc"), None);
        assert_eq!(jump("1:"), None);
        assert_eq!(jump("+"), None);
    }

    #[test]
    fn formats_clock() {
        assert_eq!(clock(Duration::from_secs(75)), "1:15");
        assert_eq!(clock(Duration::from_secs(3723)), "1:02:03");
    }
}
