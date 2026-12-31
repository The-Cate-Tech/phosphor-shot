// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! Which words on the screen are private. Rules only: the same picture always gives the
//! same answer. When in doubt it covers, because uncovering is one click.

use crate::picture::Rect;
use crate::read::Word;
use regex::Regex;
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Secret,
    Card,
    Id,
    Email,
    Phone,
    Name,
    Ip,
    Mac,
    Serial,
    Face,
}

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Kind::Secret => "Password or key",
            Kind::Card => "Card number",
            Kind::Id => "ID number",
            Kind::Email => "Email address",
            Kind::Phone => "Phone number",
            Kind::Name => "Your own names",
            Kind::Ip => "IP address",
            Kind::Mac => "Hardware address",
            Kind::Serial => "Serial number",
            Kind::Face => "Face",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub kind: Kind,
    /// What was read there. Empty for a face.
    pub text: String,
    pub rect: Rect,
    /// Covered, or left alone by the person.
    pub on: bool,
}

type Rule = (Regex, Kind, fn(&str) -> bool);

/// Tesseract mixes up digits with letters that look like them.
const D: &str = "[0-9OolI|]";

fn rules() -> &'static [Rule] {
    static R: OnceLock<Vec<Rule>> = OnceLock::new();
    R.get_or_init(|| {
        let any: fn(&str) -> bool = |_| true;
        let r = |s: &str, k: Kind, ok: fn(&str) -> bool| (Regex::new(s).unwrap(), k, ok);
        let at = "[@\u{a9}\u{ae}]";
        vec![
            // Group 1, where there is one, is the part to cover.
            r(r"(?i)\b(?:password|passwd|passphrase|passcode|pin code|token|secret|api[ _-]?key|access[ _-]?key|psk)\b(?:\s+is)?\s*[=:]\s*(\S+)", Kind::Secret, is_secret),
            r(r"(?i)(?:--(?:password|passwd|passphrase|token|secret|api-?key)|\bbearer)[\s=]+(\S+)", Kind::Secret, is_secret),
            r(r"(?i)[a-z][a-z0-9+.-]*://[^\s/@:]+:[^\s/@]+@\S+", Kind::Secret, any),
            r(r"\b(?:sk|pk|rk)[-_][A-Za-z0-9_-]{16,}|\bgh[pousr]_[A-Za-z0-9]{16,}|\bgithub_pat_\w{16,}|\bglpat-[\w-]{16,}|\b(?:AKIA|ASIA)[A-Z0-9]{12,}|\bxox[abprs]-[\w-]{10,}|\bAIza[\w-]{30,}|\beyJ[\w-]{10,}(?:\.[\w-]+)*|\btskey-[\w-]{10,}|\bhf_[A-Za-z0-9]{20,}", Kind::Secret, any),
            r(r"-----BEGIN [A-Z ]*PRIVATE KEY-----", Kind::Secret, any),
            r(r"\bSHA256:[A-Za-z0-9+/=]{20,}", Kind::Secret, any),
            r(r"[A-Za-z0-9+/_=-]{24,}", Kind::Secret, looks_random),
            r(r"\b\d(?:[ -]?\d){12,18}\b", Kind::Card, luhn),
            r(r"\b\d{3}-\d{2}-\d{4}\b", Kind::Id, any),
            r(r"(?i)\b[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}\b", Kind::Id, any),
            r(r"(?i)\b[0-9a-f]{32,}\b", Kind::Id, any),
            r(&format!(r"(?i)[a-z0-9._%+-]+\s?{at}\s?[a-z0-9-]+(?:\.[a-z0-9-]+)*\.[a-z]{{2,}}\b"), Kind::Email, any),
            r(r"(?i)\b[a-z0-9-]+\.[a-z0-9-]+\.ts\.net\b", Kind::Name, any),
            r(r"(?i)\b(?:[0-9a-fo]{2}[:-]){5,}[0-9a-fo]{2}\b", Kind::Mac, |s: &str| s.chars().any(|c| c.is_alphanumeric() && !"fF".contains(c))),
            r(r"\b(?:en|wl|ww)x[0-9a-f]{12}\b", Kind::Mac, any),
            r(&format!(r"(?:^|[^\w.])((?:{D}{{1,3}}\.){{3}}{D}{{1,3}})(?:[^\w.]|\.?$|\.\s)"), Kind::Ip, is_ip),
            r(r"(?i)(?:\b[0-9a-f]{1,4}:){7}[0-9a-f]{1,4}\b|(?:\b[0-9a-f]{1,4}(?::[0-9a-f]{1,4}){0,6})?::(?:[0-9a-f]{1,4}(?::[0-9a-f]{1,4}){0,6}\b)", Kind::Ip, is_ip6),
            r(r"(?:\+\d{1,3}[ .-]?)?(?:\(\d{3}\) ?|\b\d{3}[ .-])\d{3}[ .-]\d{4}\b", Kind::Phone, any),
            r(r"\+\d(?:[ ().-]{0,2}\d){8,14}\b", Kind::Phone, any),
            r(r"(?i)\b(?:s/n|serial(?: ?(?:number|no\.?|#))?|service tag|imei|sn)\s*[:#]\s*([a-z0-9][a-z0-9-]{4,})", Kind::Serial, has_digit),
            r(r"(?i)\b(?:serial number|service tag|imei)\s+([a-z0-9][a-z0-9-]{4,})", Kind::Serial, has_digit),
            r(r"(?:/var)?(?:/home|/run/media)/([^/\s\[\]:,;'\x22)]+)", Kind::Name, any),
        ]
    })
}

fn has_digit(s: &str) -> bool {
    s.chars().any(|c| c.is_ascii_digit())
}

/// Dots and stars already hide it.
fn is_secret(s: &str) -> bool {
    s.chars().filter(|c| c.is_alphanumeric()).count() >= 3
}

/// A long run of capitals, small letters and digits together is a key, not a word or a path.
fn looks_random(s: &str) -> bool {
    let n = |f: fn(&char) -> bool| s.chars().filter(f).count();
    let (up, low, dig) = (n(char::is_ascii_uppercase), n(char::is_ascii_lowercase), n(char::is_ascii_digit));
    let parts = s.split(['/', '-', '_']).filter(|p| p.len() >= 16).count();
    parts > 0 && up >= 3 && low >= 3 && dig >= 2
}

fn luhn(s: &str) -> bool {
    let d: Vec<u32> = s.chars().filter_map(|c| c.to_digit(10)).collect();
    let sum: u32 = d
        .iter()
        .rev()
        .enumerate()
        .map(|(i, &x)| {
            if i % 2 == 0 {
                x
            } else if x > 4 {
                x * 2 - 9
            } else {
                x * 2
            }
        })
        .sum();
    (13..=19).contains(&d.len()) && sum.is_multiple_of(10) && d.iter().any(|x| *x != d[0])
}

fn is_ip(s: &str) -> bool {
    let t: String = s
        .chars()
        .map(|c| {
            if "Oo".contains(c) {
                '0'
            } else if "lI|".contains(c) {
                '1'
            } else {
                c
            }
        })
        .collect();
    // These are the same on every PC.
    s.chars().filter(char::is_ascii_digit).count() >= 3
        && t.split('.').all(|p| p.parse::<u32>().is_ok_and(|n| n < 256))
        && !["127.", "0.", "255."].iter().any(|p| t.starts_with(p))
}

/// Not a clock, not `std::fs`.
fn is_ip6(s: &str) -> bool {
    s.len() >= 6 && has_digit(s)
}

/// A line of text, and for every byte of it the word it came from.
struct Line {
    text: String,
    from: Vec<usize>,
}

fn join(words: &[&Word], tight: bool) -> Line {
    let mut l = Line { text: String::new(), from: vec![] };
    for (i, w) in words.iter().enumerate() {
        // Tesseract likes to put spaces into addresses: "192.168. 1.23".
        let glue = |c: Option<char>| c.is_some_and(|c| ".:@-_".contains(c));
        if i > 0 && !(tight && (glue(l.text.chars().next_back()) || glue(w.text.chars().next()))) {
            l.text.push(' ');
            l.from.push(i);
        }
        l.text.push_str(&w.text);
        l.from.resize(l.text.len(), i);
    }
    l
}

/// Everything private in the words Tesseract read. `own` are this PC's own names.
pub fn private(words: &[Word], own: &[(String, Kind)]) -> Vec<Found> {
    let mut all: Vec<Found> = vec![];
    let mut lines: Vec<Vec<&Word>> = vec![];
    for w in words {
        match lines.last_mut().filter(|l| l[0].line == w.line) {
            Some(l) => l.push(w),
            None => lines.push(vec![w]),
        }
    }
    let own: Vec<(Regex, Kind)> =
        own.iter().filter_map(|(w, k)| Regex::new(&format!("(?i){}", regex::escape(w).replace(' ', r"\s+"))).ok().map(|r| (r, *k))).collect();
    for ws in &lines {
        for tight in [false, true] {
            let l = join(ws, tight);
            let mut hit = |a: usize, b: usize, kind: Kind| {
                let (i, j) = (l.from[a], l.from[b - 1]);
                let rect = ws[i..=j].iter().map(|w| w.rect).reduce(Rect::with).unwrap();
                add(&mut all, Found { kind, text: l.text[a..b].trim().to_string(), rect, on: true });
            };
            for (re, kind, ok) in rules() {
                for c in re.captures_iter(&l.text) {
                    let m = c.get(1).or(c.get(0)).unwrap();
                    if !m.is_empty() && ok(m.as_str()) {
                        hit(m.start(), m.end(), *kind);
                    }
                }
            }
            for (re, kind) in &own {
                for m in re.find_iter(&l.text) {
                    let letter = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
                    if !letter(l.text[..m.start()].chars().next_back()) && !letter(l.text[m.end()..].chars().next()) {
                        hit(m.start(), m.end(), *kind);
                    }
                }
            }
        }
    }
    all.sort_by_key(|f| (f.rect.y, f.rect.x));
    all
}

/// One box where two rules found the same thing.
pub fn add(all: &mut Vec<Found>, mut f: Found) {
    // Joining two can bring the result onto a third.
    while let Some(i) = all.iter().position(|o| {
        let both = o.rect.overlap(f.rect);
        both * 10 >= o.rect.area().min(f.rect.area()) * 6 && (o.kind == Kind::Face) == (f.kind == Kind::Face)
    }) {
        let o = all.remove(i);
        f.rect = f.rect.with(o.rect);
        // The longer reading knows better what it is; between equals, the more private kind.
        if (o.text.len(), f.kind) > (f.text.len(), o.kind) {
            (f.kind, f.text) = (o.kind, o.text);
        }
    }
    all.push(f);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn see(t: &str) -> Vec<(Kind, String)> {
        let mut x = 0;
        let w: Vec<Word> = t
            .split(' ')
            .map(|s| {
                let w = 10 * s.chars().count() as u32;
                x += w + 10;
                Word { text: s.into(), line: 1, rect: Rect { x: x - w - 10, y: 0, w, h: 20 }, sure: 90.0 }
            })
            .collect();
        private(&w, &[("bluebird".into(), Kind::Name), ("Maple Street 12".into(), Kind::Name)]).into_iter().map(|f| (f.kind, f.text)).collect()
    }

    #[test]
    fn finds_what_is_private() {
        for (t, kind, what) in [
            ("write to dan@example.com today", Kind::Email, "dan@example.com"),
            ("write to dan\u{a9}example.com today", Kind::Email, "dan\u{a9}example.com"),
            ("dan @example.com", Kind::Email, "dan @example.com"),
            ("inet 192.168.1.23/24 brd", Kind::Ip, "192.168.1.23"),
            ("from 192.168. 1.23 port", Kind::Ip, "192.168.1.23"),
            ("at 1O.0.0.7", Kind::Ip, "1O.0.0.7"),
            ("Server is 10.0.0.7.", Kind::Ip, "10.0.0.7"),
            ("inet6 fe80::3e7c:3fff:fe1e:229a/64", Kind::Ip, "fe80::3e7c:3fff:fe1e:229a"),
            ("link/ether 3c:7c:3f:1e:22:9a brd", Kind::Mac, "3c:7c:3f:1e:22:9a"),
            ("call (919) 555-0142 now", Kind::Phone, "(919) 555-0142"),
            ("call +44 20 7946 0958", Kind::Phone, "+44 20 7946 0958"),
            ("Password: hunter2", Kind::Secret, "hunter2"),
            ("export TOKEN=abc123def", Kind::Secret, "abc123def"),
            ("ghp_A1b2C3d4E5f6G7h8I9j0K1l2", Kind::Secret, "ghp_A1b2C3d4E5f6G7h8I9j0K1l2"),
            ("wJalrXUtnFEMI7K7MDENGbPxRfiCYEXAMPLEKEY", Kind::Secret, "wJalrXUtnFEMI7K7MDENGbPxRfiCYEXAMPLEKEY"),
            ("git clone https://me:pw@host.org/x", Kind::Secret, "https://me:pw@host.org/x"),
            ("card 4111 1111 1111 1111 ok", Kind::Card, "4111 1111 1111 1111"),
            ("SSN 078-05-1120", Kind::Id, "078-05-1120"),
            ("Serial Number: S5H9NS0N123456", Kind::Serial, "S5H9NS0N123456"),
            ("mia@bluebird:~$ ls", Kind::Name, "bluebird"),
            ("joined Maple Street 12 again", Kind::Name, "Maple Street 12"),
            ("saved in /home/dan/Documents", Kind::Name, "dan"),
        ] {
            let got = see(t);
            assert!(got.iter().any(|g| g.0 == kind && g.1 == what), "{t}: {got:?}");
        }
    }

    #[test]
    fn leaves_ordinary_things() {
        for t in [
            "at 12:34:56 on 2026-12-30 listening on 127.0.0.1:631 and 0.0.0.0",
            "kernel 6.12.0-264.16.1.el10_3.x86_64 on Rocky Linux 10.3",
            "version 1.2.3.4567 costs $1,299.00",
            "core::option::unwrap_failed std::fs::read",
            "Password: \u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}",
            "enter your password and continue",
            "order 1234 5678 9012 3456",
            "io.github.the_cate_tech.PhosphorShot /usr/share/applications/something-long-here",
            "bluebirds sing",
        ] {
            assert_eq!(see(t), [], "{t}");
        }
    }

    #[test]
    fn two_rules_give_one_box() {
        assert_eq!(see("token: ghp_A1b2C3d4E5f6G7h8I9j0K1l2").len(), 1);
        assert_eq!(see("192.168. 1.23").len(), 1);
        let r = Rect { x: 0, y: 0, w: 50, h: 10 };
        let f = |kind, text: &str| Found { kind, text: text.into(), rect: r, on: true };
        let mut all = vec![f(Kind::Phone, "192.168.4017")];
        add(&mut all, f(Kind::Ip, "192.168.40.17"));
        assert_eq!(all, [f(Kind::Ip, "192.168.40.17")]);
    }
}
