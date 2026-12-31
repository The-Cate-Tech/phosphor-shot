// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! Names that are private on this very PC: yours, the computer's, your Wi-Fi's, your drives'
//! serial numbers. Grown from Doctor's redactor (petra-checks, redact.rs).

use crate::find::Kind;
use crate::run::{ask, program};

/// Names that say nothing about anyone, and would cover half the screen.
const COMMON: [&str; 27] = [
    "root",
    "user",
    "admin",
    "localhost",
    "linux",
    "rocky",
    "desktop",
    "laptop",
    "home",
    "pc",
    "server",
    "workstation",
    "guest",
    "test",
    "fedora",
    "redhat",
    "kernel",
    "system",
    "nas",
    "none",
    "default",
    "service",
    "network",
    "error",
    "failed",
    "dnf",
    "not",
];

pub fn words() -> Vec<(String, Kind)> {
    let read = |p: &str| std::fs::read_to_string(p).unwrap_or_default();
    let said = |a: &[&str]| {
        let mut c = program(a[0]);
        c.args(&a[1..]);
        ask(c, 5).map(|d| d.out).unwrap_or_default()
    };
    collect(
        &[read("/proc/sys/kernel/hostname"), read("/etc/hostname")],
        &read("/etc/passwd"),
        &said(&["lsblk", "-dno", "SERIAL"]),
        &said(&["nmcli", "-t", "-f", "NAME,TYPE", "connection", "show"]),
    )
}

fn collect(hosts: &[String], passwd: &str, serials: &str, networks: &str) -> Vec<(String, Kind)> {
    let mut all: Vec<(String, Kind)> = vec![];
    let mut add = |w: &str, k: Kind| {
        let w = w.trim();
        if w.chars().count() >= 3 && !COMMON.contains(&w.to_lowercase().as_str()) && !all.iter().any(|x| x.0.eq_ignore_ascii_case(w)) {
            all.push((w.to_string(), k));
        }
    };
    for h in hosts {
        add(h, Kind::Name);
        add(h.split('.').next().unwrap_or(""), Kind::Name);
    }
    for l in passwd.lines() {
        let f: Vec<&str> = l.split(':').collect();
        if f.len() < 6 || !f[2].parse::<u32>().is_ok_and(|u| (1000..60000).contains(&u)) {
            continue;
        }
        let full = f[4].split(',').next().unwrap_or("");
        add(full, Kind::Name);
        full.split_whitespace().for_each(|p| add(p, Kind::Name));
        add(f[0], Kind::Name);
    }
    serials.split_whitespace().filter(|s| s.len() >= 6).for_each(|s| add(s, Kind::Serial));
    // Wi-Fi names say where you live.
    for l in networks.lines() {
        if let Some((name, kind)) = l.rsplit_once(':') {
            if ["wireless", "vpn", "wireguard"].iter().any(|k| kind.contains(k)) {
                add(&name.replace("\\:", ":"), Kind::Name);
            }
        }
    }
    all.sort_by_key(|w| std::cmp::Reverse(w.0.len()));
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_who_and_where_but_not_everyday_words() {
        let w = collect(
            &["bluebird.lan\n".into()],
            "root:x:0:0:root:/root:/bin/bash\nmia:x:1000:1000:Mia Example,,,:/home/mia:/bin/bash\n",
            "S5H9NS0N123456\n\n",
            "Maple Street 12:802-11-wireless\nWired connection 1:802-3-ethernet\n",
        );
        for x in ["bluebird", "bluebird.lan", "Mia Example", "mia", "Example", "S5H9NS0N123456", "Maple Street 12"] {
            assert!(w.iter().any(|v| v.0.eq_ignore_ascii_case(x)), "{x}: {w:?}");
        }
        assert!(!w.iter().any(|v| v.0 == "root" || v.0.starts_with("Wired")));
    }
}
