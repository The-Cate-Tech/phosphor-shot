// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! The engine. The window and the terminal both use it.

pub mod faces;
pub mod find;
pub mod keep;
pub mod own;
pub mod picture;
pub mod portal;
pub mod printkey;
pub mod read;
pub mod record;
pub mod run;
pub mod selftest;
pub mod settings;

pub const APP_ID: &str = "io.github.the_cate_tech.PhosphorShot";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const BYLINE: &str = "By Dennis Godowsky, a.k.a. Cate-Tech";
pub const HOME_PAGE: &str = "https://github.com/The-Cate-Tech/phosphor-shot";
