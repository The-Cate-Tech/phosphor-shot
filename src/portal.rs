// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! The desktop's own pickers, through xdg-desktop-portal. Shot can't look at the screen by
//! itself: every picture and every recording starts with the person choosing what to show.

use crate::APP_ID;
use futures_channel::oneshot;
use gtk::gio::prelude::*;
use gtk::glib::variant::{ObjectPath, ToVariant};
use gtk::{gio, glib};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::os::fd::OwnedFd;
use std::path::PathBuf;
use std::rc::Rc;

const BUS: &str = "org.freedesktop.portal.Desktop";
const PATH: &str = "/org/freedesktop/portal/desktop";
type Extra = HashMap<String, glib::Variant>;

/// Not a failure: the person changed their mind.
pub const CANCELLED: &str = "cancelled";
const ENDED: &str = "The desktop ended the question.";

/// Say who we are, so that the desktop's questions name Phosphor Shot. Must come before
/// anything else talks to the portal, GTK included: the first contact settles the name.
pub fn introduce() {
    let Ok(c) = gio::bus_get_sync(gio::BusType::Session, gio::Cancellable::NONE) else { return };
    let a = (APP_ID, Extra::new()).to_variant();
    // Older portals don't know this. Fine.
    let _ = c.call_sync(
        Some(BUS),
        PATH,
        "org.freedesktop.host.portal.Registry",
        "Register",
        Some(&a),
        None,
        gio::DBusCallFlags::NONE,
        3000,
        gio::Cancellable::NONE,
    );
}

async fn bus() -> Result<gio::DBusConnection, String> {
    gio::bus_get_future(gio::BusType::Session).await.map_err(|e| format!("There's no desktop to ask: {e}"))
}

fn token() -> String {
    thread_local!(static N: Cell<u32> = const { Cell::new(0) });
    let n = N.get() + 1;
    N.set(n);
    format!("shot{}_{n}", std::process::id())
}

/// Ask, and wait for the person's answer. `args` gets the options with the token in them.
async fn ask(c: &gio::DBusConnection, face: &str, method: &str, args: impl FnOnce(Extra) -> glib::Variant) -> Result<Extra, String> {
    let t = token();
    let me = c.unique_name().map(|n| n.trim_start_matches(':').replace('.', "_")).unwrap_or_default();
    let path = format!("{PATH}/request/{me}/{t}");
    let (tx, rx) = oneshot::channel();
    let tx = RefCell::new(Some(tx));
    let _heard = c.subscribe_to_signal(
        Some(BUS),
        Some("org.freedesktop.portal.Request"),
        Some("Response"),
        Some(&path),
        None,
        gio::DBusSignalFlags::NONE,
        move |s| {
            if let Some(tx) = tx.take() {
                let _ = tx.send(s.parameters.clone());
            }
        },
    );
    let mut e = Extra::new();
    e.insert("handle_token".into(), t.to_variant());
    c.call_future(Some(BUS), PATH, face, method, Some(&args(e)), None, gio::DBusCallFlags::NONE, -1)
        .await
        .map_err(|e| {
            if e.matches(gio::DBusError::UnknownMethod) || e.matches(gio::DBusError::UnknownInterface) || e.matches(gio::DBusError::ServiceUnknown) {
                "This desktop doesn't offer Shot a way to choose what to show. It needs xdg-desktop-portal and the part for your desktop, like xdg-desktop-portal-gnome.".to_string()
            } else {
                format!("The desktop's picker didn't start: {}", e.message())
            }
        })?;
    let v = rx.await.map_err(|_| "The desktop didn't answer.".to_string())?;
    let (code, extra) = v.get::<(u32, Extra)>().ok_or("The desktop's answer made no sense.")?;
    match code {
        0 => Ok(extra),
        1 => Err(CANCELLED.into()),
        _ => Err(ENDED.into()),
    }
}

/// The desktop's screenshot tool: an area, a window or a screen. Gives the file it made.
pub async fn screenshot() -> Result<PathBuf, String> {
    let c = bus().await?;
    let r = ask(&c, "org.freedesktop.portal.Screenshot", "Screenshot", |mut e| {
        e.insert("interactive".into(), true.to_variant());
        e.insert("modal".into(), true.to_variant());
        ("", e).to_variant()
    })
    .await
    // GNOME says "ended" when the person presses Escape.
    .map_err(|e| if e == ENDED { CANCELLED.into() } else { e })?;
    let uri = r.get("uri").and_then(|u| u.get::<String>()).ok_or("The desktop gave no picture.")?;
    gio::File::for_uri(&uri).path().ok_or_else(|| "The desktop's picture isn't a file.".into())
}

/// One screen or window that the person picked. Sharing ends when this is dropped.
pub struct Share {
    c: gio::DBusConnection,
    session: ObjectPath,
    pub fd: OwnedFd,
    pub node: u32,
    pub window: bool,
    ended: Rc<Cell<bool>>,
    _heard: gio::SignalSubscription,
}

impl Share {
    /// The person pressed the desktop's own Stop, or the window was closed.
    pub fn ended(&self) -> bool {
        self.ended.get()
    }
}

fn close(c: &gio::DBusConnection, session: &str) {
    c.call(Some(BUS), session, "org.freedesktop.portal.Session", "Close", None, None, gio::DBusCallFlags::NONE, 1000, gio::Cancellable::NONE, |_| {});
}

impl Drop for Share {
    fn drop(&mut self) {
        if !self.ended.get() {
            close(&self.c, self.session.as_str());
        }
    }
}

pub async fn share() -> Result<Share, String> {
    const CAST: &str = "org.freedesktop.portal.ScreenCast";
    let c = bus().await?;
    let r = ask(&c, CAST, "CreateSession", |mut e| {
        e.insert("session_handle_token".into(), token().to_variant());
        (e,).to_variant()
    })
    .await?;
    let s = r.get("session_handle").and_then(|s| s.get::<String>()).ok_or("The desktop opened no session.")?;
    let session = ObjectPath::try_from(s).map_err(|_| "The desktop opened no session.")?;
    let r = pick(&c, CAST, &session).await;
    if r.is_err() {
        close(&c, session.as_str());
    }
    r
}

async fn pick(c: &gio::DBusConnection, cast: &str, session: &ObjectPath) -> Result<Share, String> {
    let ended = Rc::new(Cell::new(false));
    let e = ended.clone();
    let heard = c.subscribe_to_signal(
        Some(BUS),
        Some("org.freedesktop.portal.Session"),
        Some("Closed"),
        Some(session.as_str()),
        None,
        gio::DBusSignalFlags::NONE,
        move |_| e.set(true),
    );
    ask(c, cast, "SelectSources", |mut e| {
        // Screens and windows, one of them, with the pointer drawn in. No token to skip the
        // question next time: Shot never records without being asked.
        e.insert("types".into(), 3u32.to_variant());
        e.insert("multiple".into(), false.to_variant());
        e.insert("cursor_mode".into(), 2u32.to_variant());
        (session.clone(), e).to_variant()
    })
    .await?;
    let r = ask(c, cast, "Start", |e| (session.clone(), "", e).to_variant()).await?;
    let all = r.get("streams").and_then(|s| s.get::<Vec<(u32, Extra)>>()).unwrap_or_default();
    let (node, extra) = all.into_iter().next().ok_or("Nothing was picked.")?;
    let window = extra.get("source_type").and_then(|t| t.get::<u32>()) == Some(2);
    let (_, fds) = c
        .call_with_unix_fd_list_future(
            Some(BUS),
            PATH,
            cast,
            "OpenPipeWireRemote",
            Some(&(session.clone(), Extra::new()).to_variant()),
            None,
            gio::DBusCallFlags::NONE,
            10_000,
            gio::UnixFDList::NONE,
        )
        .await
        .map_err(|e| format!("The screen can't be read: {}", e.message()))?;
    let fd = fds.and_then(|l| l.get(0).ok()).ok_or("The screen can't be read.")?;
    Ok(Share { c: c.clone(), session: session.clone(), fd, node, window, ended, _heard: heard })
}
