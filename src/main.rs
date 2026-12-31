// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! `phosphor-shot` opens the window; with a command it works in the terminal.

mod gui;

use phosphor_shot::find::{private, Found};
use phosphor_shot::picture::{bytes, draw, open, Work};
use phosphor_shot::run::Stop;
use phosphor_shot::settings::Settings;
use phosphor_shot::{faces, keep, own, printkey, read, selftest, BYLINE, HOME_PAGE, VERSION};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const HELP: &str = "\
Usage: phosphor-shot [FILE...]             open the window, with pictures if you name any
       phosphor-shot capture [SECONDS]     take a screenshot now, or after some seconds
       phosphor-shot record                open the recording page
       phosphor-shot stop                  stop recording and save
       phosphor-shot find FILE...          list what's private in a picture
       phosphor-shot cover FILE...         save a covered copy beside each picture
       phosphor-shot print-key [shot|gnome]
                                           what the Print key does; change it
       phosphor-shot --selftest | --version | --help

Options for find and cover:
      --no-faces        text only
  -l, --language CODE   language in the picture, like eng or spa
  -o, --folder FOLDER   where covered copies go

The picture you name is never changed, and no file is ever replaced.
Shot can miss things. Look a picture over before you share it.
Nothing goes to the internet.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args_os().skip(1).map(|a| a.to_string_lossy().into_owned()).collect();
    if let Err(e) = gst::init() {
        eprintln!("GStreamer doesn't start: {e}");
        return ExitCode::FAILURE;
    }
    let rest = args.get(1..).unwrap_or_default();
    let r = match args.first().map(String::as_str) {
        Some("--version" | "-V") => {
            println!("Phosphor Shot {VERSION}\n{BYLINE}\n{HOME_PAGE}\nGPL-3.0-or-later");
            Ok(())
        }
        Some("--help" | "-h" | "help") => {
            println!("{HELP}");
            Ok(())
        }
        Some("--selftest") => return if selftest::run() { ExitCode::SUCCESS } else { ExitCode::FAILURE },
        Some("find") => pictures(rest, false),
        Some("cover") => pictures(rest, true),
        Some("print-key") => print_key(rest.first().map(String::as_str)),
        Some("capture") if rest.first().is_some_and(|n| n.parse::<u32>().map_or(true, |n| n > 60)) => {
            Err("capture takes a number of seconds, up to 60".into())
        }
        Some(o) if o.starts_with('-') => Err(format!("I don't know {o}. See phosphor-shot --help")),
        _ => return gui::start(&args),
    };
    match r {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn pictures(a: &[String], cover: bool) -> Result<(), String> {
    let (mut files, mut look, mut language, mut folder) = (vec![], true, Settings::load().language, None);
    let mut it = a.iter();
    while let Some(k) = it.next() {
        match k.as_str() {
            "--no-faces" => look = false,
            "-l" | "--language" => language = it.next().cloned().ok_or("--language needs a code, like eng")?,
            "-o" | "--folder" => folder = Some(PathBuf::from(it.next().ok_or("--folder needs a folder")?)),
            k if k.starts_with('-') => return Err(format!("I don't know {k}. See phosphor-shot --help")),
            f => files.push(PathBuf::from(f)),
        }
    }
    if files.is_empty() {
        return Err("Which picture? See phosphor-shot --help".into());
    }
    if language.is_empty() || !language.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '+') {
        return Err("A language is a code like eng, or eng+spa for two".into());
    }
    let own = own::words();
    for f in &files {
        let i = open(f)?;
        let mut found: Vec<Found> = private(&read::words(&i, &language, &Stop::default())?, &own);
        if look {
            found.extend(faces::faces(&i));
        }
        if !cover {
            println!("{}: {} found", f.display(), found.len());
            for x in &found {
                println!("  {:<17} {}  at {},{} size {}x{}", x.kind.label(), x.text, x.rect.x, x.rect.y, x.rect.w, x.rect.h);
            }
            continue;
        }
        let jpg = f.extension().is_some_and(|e| e.eq_ignore_ascii_case("jpg") || e.eq_ignore_ascii_case("jpeg"));
        let kind = if jpg { "jpg" } else { "png" };
        let work = Work { found, ..Work::default() };
        let data = bytes(&draw(&i, &work, true), kind)?;
        let beside = f.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
        let name = format!("{} (covered)", f.file_stem().unwrap_or_default().to_string_lossy());
        let to = keep::save(&data, folder.as_deref().unwrap_or(beside), &name, kind)?;
        eprintln!("{} covered", work.covered());
        println!("{}", to.display());
    }
    Ok(())
}

fn print_key(want: Option<&str>) -> Result<(), String> {
    let mut s = Settings::load();
    match want {
        Some("shot") => printkey::take(&mut s)?,
        Some("gnome") => printkey::give_back(&mut s)?,
        Some(x) => return Err(format!("{x} isn't shot or gnome")),
        None => {}
    }
    if want.is_some() {
        s.asked_print = true;
        s.save();
    }
    println!("{}", if printkey::ours() { "The Print key opens Phosphor Shot." } else { "The Print key belongs to the desktop." });
    Ok(())
}
