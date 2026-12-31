// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! Recording a screen or window that the person picked. Nothing in a recording is covered.
//! No codec is carried or downloaded: WebM works everywhere, MP4 when the system can.
//! The encoder list and its settings come from Phosphor React.

use gst::glib;
use gst::prelude::*;
use gst_video::prelude::*;
use std::os::fd::AsRawFd;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

/// Phosphor Mic's name in PipeWire.
const PHOSPHOR_MIC: &str = "phosphor_mic";

/// Element, raw format, where it runs. The first one that really works is used.
const H264: [(&str, &str, &str); 6] = [
    ("nvh264enc", "NV12", "graphics card"),
    ("nvcudah264enc", "NV12", "graphics card"),
    ("vah264enc", "NV12", "graphics card"),
    ("vaapih264enc", "NV12", "graphics card"),
    ("x264enc", "I420", "processor"),
    ("openh264enc", "I420", "processor"),
];

#[derive(Clone, Debug)]
pub struct Mic {
    pub label: String,
    pub name: String,
}

pub fn mics() -> Vec<Mic> {
    let m = gst::DeviceMonitor::new();
    m.add_filter(Some("Audio/Source"), None);
    if m.start().is_err() {
        return vec![];
    }
    let mut out: Vec<Mic> = vec![];
    for d in m.devices() {
        let p = d.properties();
        let get = |k: &str| p.as_ref().and_then(|p| p.get::<String>(k).ok());
        let Some(name) = get("node.name") else { continue };
        if get("device.class").as_deref() == Some("monitor") || name.ends_with(".monitor") || out.iter().any(|x| x.name == name) {
            continue;
        }
        let label = if name == PHOSPHOR_MIC { "Phosphor Mic (cleaned up)".into() } else { d.display_name().to_string() };
        out.push(Mic { label, name });
    }
    m.stop();
    out.sort_by_key(|m| (m.name != PHOSPHOR_MIC, m.label.clone()));
    out
}

pub struct Plan {
    /// mp4 or webm
    pub format: &'static str,
    pub fps: u32,
    pub mic: Option<String>,
    pub pc_sound: bool,
}

pub enum Source {
    /// PipeWire's connection, the number of the stream, and whether it's one window
    Screen(i32, u32, bool),
    /// A moving test picture and a tone, for the self-test
    Pretend,
}

/// Seconds without anything moving before Shot stops waiting for a file's end.
const GIVE_UP: u32 = 45;

pub struct Recorder {
    pipeline: gst::Pipeline,
    pub file: PathBuf,
    pub encoder: String,
}

fn make(name: &str) -> Result<gst::Element, String> {
    gst::ElementFactory::make(name).build().map_err(|_| format!("GStreamer's \u{201c}{name}\u{201d} is missing on this PC."))
}

fn caps(s: &str) -> Result<gst::Element, String> {
    let e = make("capsfilter")?;
    e.set_property("caps", s.parse::<gst::Caps>().map_err(|e| e.to_string())?);
    Ok(e)
}

/// Encoders have different names and types for the same thing, also from version to version.
fn set(e: &gst::Element, name: &str, v: i64) -> bool {
    let Some(p) = e.find_property(name) else { return false };
    let t = p.value_type();
    if t == u32::static_type() {
        e.set_property(name, v.clamp(0, i64::from(u32::MAX)) as u32);
    } else if t == i32::static_type() {
        e.set_property(name, v.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32);
    } else if t == i64::static_type() {
        e.set_property(name, v);
    } else if t == bool::static_type() {
        e.set_property(name, v != 0);
    } else {
        return false;
    }
    true
}

fn choose(e: &gst::Element, name: &str, v: &str) {
    // An unknown value would end the program, so ask first.
    let known =
        e.find_property(name).and_then(|p| p.downcast::<glib::ParamSpecEnum>().ok()).is_some_and(|p| p.enum_class().value_by_nick(v).is_some());
    if known {
        e.set_property_from_str(name, v);
    }
}

fn h264(name: &str, kbps: i64, fps: u32) -> Result<gst::Element, String> {
    let e = make(name)?;
    let gop = i64::from(fps) * 2;
    if name == "openh264enc" {
        set(&e, "bitrate", kbps * 1000);
        set(&e, "gop-size", gop);
    } else {
        set(&e, "bitrate", kbps);
        choose(&e, "speed-preset", "veryfast");
        let _ = set(&e, "gop-size", gop) || set(&e, "key-int-max", gop) || set(&e, "keyframe-period", gop);
    }
    Ok(e)
}

/// Being listed isn't enough: after a driver update NVENC is there and refuses to start.
pub fn working_h264() -> Option<(&'static str, &'static str, &'static str)> {
    static W: OnceLock<Option<(&'static str, &'static str, &'static str)>> = OnceLock::new();
    *W.get_or_init(|| {
        H264.into_iter().find(|(name, format, _)| {
            let try_it = || -> Result<bool, String> {
                let p = gst::Pipeline::new();
                let src = make("videotestsrc")?;
                src.set_property("num-buffers", 5i32);
                let all = [
                    src,
                    caps(&format!("video/x-raw,format={format},width=640,height=360,framerate=30/1"))?,
                    h264(name, 2000, 30)?,
                    make("fakesink")?,
                ];
                p.add_many(&all).map_err(|e| e.to_string())?;
                gst::Element::link_many(&all).map_err(|e| e.to_string())?;
                let ok = p.set_state(gst::State::Playing).is_ok()
                    && p.bus()
                        .unwrap()
                        .timed_pop_filtered(gst::ClockTime::from_seconds(5), &[gst::MessageType::Eos, gst::MessageType::Error])
                        .is_some_and(|m| m.type_() == gst::MessageType::Eos);
                let _ = p.set_state(gst::State::Null);
                Ok(ok)
            };
            gst::ElementFactory::find(name).is_some() && try_it().unwrap_or(false)
        })
    })
}

/// What "auto", "mp4" or "webm" comes down to here.
pub fn format(want: &str) -> Result<&'static str, String> {
    match want {
        "webm" => Ok("webm"),
        "mp4" => working_h264().map(|_| "mp4").ok_or_else(|| {
            "This PC has no H.264 encoder, which MP4 needs. Choose WebM, or install an encoder; Shot doesn't bring one, because of patents.".into()
        }),
        _ => Ok(if working_h264().is_some() { "mp4" } else { "webm" }),
    }
}

impl Recorder {
    pub fn start(source: Source, plan: &Plan, file: &Path) -> Result<Recorder, String> {
        let p = gst::Pipeline::new();
        let mut r = Recorder { pipeline: p.clone(), file: file.to_path_buf(), encoder: String::new() };
        // The PC's own clock. A source's clock stops when that source goes away.
        p.use_clock(Some(&gst::SystemClock::obtain()));
        r.encoder = build(&p, &source, plan, file)?;
        if p.set_state(gst::State::Playing).is_err() {
            let why = p.bus().and_then(|b| b.pop_filtered(&[gst::MessageType::Error])).map(|m| words(&m));
            return Err(why.unwrap_or_else(|| "The recording didn't start.".into()));
        }
        Ok(r)
    }

    /// Something went wrong since the last look?
    pub fn trouble(&self) -> Option<String> {
        self.pipeline.bus().and_then(|b| b.pop_filtered(&[gst::MessageType::Error])).map(|m| words(&m))
    }

    pub fn seconds(&self) -> u64 {
        self.pipeline.current_running_time().map_or(0, |t| t.seconds())
    }

    /// End the file properly. Takes a moment, so not on the window's thread.
    pub fn stop(self) -> Result<PathBuf, String> {
        let bus = self.pipeline.bus().unwrap();
        let end = |by: &str| {
            for e in self.pipeline.children().into_iter().filter(|e| e.name().starts_with(by)) {
                if let Some(s) = e.static_pad("sink") {
                    s.send_event(gst::event::Eos::new());
                }
            }
        };
        // Into the queues, not the sources: a source that hangs can't hold it up. The picture's
        // first queue, so that pictures a slow PC hasn't got to yet still make it in.
        end("first_video");
        end("last_audio");
        // A slow PC can still have seconds of pictures to encode. Only give up when nothing moves.
        let waiting: Vec<_> = ["first_video", "last_video", "last_audio"].iter().filter_map(|n| self.pipeline.by_name(n)).collect();
        let progress = || {
            let left: Vec<u32> = waiting.iter().map(|q| q.property("current-level-buffers")).collect();
            (std::fs::metadata(&self.file).map_or(0, |m| m.len()), left)
        };
        let (mut before, mut still) = (progress(), 0);
        let m = loop {
            let m = bus.timed_pop_filtered(gst::ClockTime::from_seconds(1), &[gst::MessageType::Eos, gst::MessageType::Error]);
            let now = progress();
            still = if now == before { still + 1 } else { 0 };
            before = now;
            if m.is_some() || still >= GIVE_UP {
                break m;
            }
        };
        let _ = self.pipeline.set_state(gst::State::Null);
        let size = std::fs::metadata(&self.file).map_or(0, |m| m.len());
        match m {
            Some(m) if m.type_() == gst::MessageType::Eos && size > 0 => match reads_back(&self.file) {
                true => Ok(self.file.clone()),
                false => Err(format!("The recording is there, but Shot can't read it back, so it may be damaged: {}", self.file.display())),
            },
            Some(m) if m.type_() == gst::MessageType::Error => Err(words(&m)),
            _ if size > 0 => Err(format!("The recording wasn't finished properly. What there is of it: {}", self.file.display())),
            _ => {
                let _ = std::fs::remove_file(&self.file);
                Err("Nothing was recorded.".into())
            }
        }
    }
}

impl Drop for Recorder {
    fn drop(&mut self) {
        let _ = self.pipeline.set_state(gst::State::Null);
    }
}

fn words(m: &gst::Message) -> String {
    match m.view() {
        gst::MessageView::Error(e) => {
            eprintln!("phosphor-shot: {} ({:?})", e.error(), e.debug());
            let from = e.src().map(|s| s.name().to_string()).unwrap_or_default();
            if from.starts_with("mic") || from.starts_with("pc") {
                format!("The sound stopped working: {}", e.error())
            } else {
                format!("The recording stopped: {}", e.error())
            }
        }
        _ => "The recording stopped.".into(),
    }
}

fn build(p: &gst::Pipeline, source: &Source, plan: &Plan, file: &Path) -> Result<String, String> {
    let add = |all: &[&gst::Element]| -> Result<(), String> {
        p.add_many(all.iter().copied()).map_err(|e| e.to_string())?;
        gst::Element::link_many(all.iter().copied()).map_err(|_| "Two parts of the recording don't fit together on this PC.".to_string())
    };
    let mux = make(if plan.format == "mp4" { "mp4mux" } else { "webmmux" })?;
    if plan.format == "mp4" {
        // Readable up to the last second if the PC dies, an ordinary file otherwise.
        set(&mux, "fragment-duration", 1000);
        choose(&mux, "fragment-mode", "first-moov-then-finalise");
    }
    let sink = make("filesink")?;
    sink.set_property("location", file.to_string_lossy().as_ref());
    sink.set_property("async", false);
    add(&[&mux, &sink])?;

    // Picture
    let src = match source {
        Source::Screen(fd, node, _) => {
            let s = make("pipewiresrc")?;
            s.set_property("fd", *fd);
            s.set_property("path", node.to_string());
            // Its own stamps can stick: every picture at 42 ms, and eight seconds become a fast
            // two. So each one gets the recording's time when it arrives.
            s.static_pad("src").unwrap().add_probe(gst::PadProbeType::BUFFER, |pad, i| {
                let now = pad.parent_element().and_then(|e| e.current_running_time());
                if let (Some(gst::PadProbeData::Buffer(b)), Some(now)) = (&mut i.data, now) {
                    let b = b.make_mut();
                    b.set_pts(now);
                    b.set_dts(gst::ClockTime::NONE);
                }
                gst::PadProbeReturn::Ok
            });
            // A still screen sends nothing; repeat the last picture so time goes on.
            set(&s, "keepalive-time", 500);
            s
        }
        Source::Pretend => {
            let s = make("videotestsrc")?;
            s.set_property("is-live", true);
            choose(&s, "pattern", "ball");
            s
        }
    };
    let window = matches!(source, Source::Screen(_, _, true));
    // With transparency where the desktop has it: that shows where a window ends.
    let wish = caps(if window { "video/x-raw,format={BGRA,RGBA,ARGB,ABGR}; video/x-raw" } else { "video/x-raw" })?;
    // Fixing the size at the first picture asks everything before it to agree on a format again.
    // PipeWire's source then starts over with the desktop in the middle of the stream and, one
    // time in ten, never gets another picture. It has agreed already, so it needn't hear of it.
    wish.static_pad("sink").unwrap().add_probe(gst::PadProbeType::EVENT_UPSTREAM, |_, i| match &i.data {
        Some(gst::PadProbeData::Event(e)) if e.type_() == gst::EventType::Reconfigure => gst::PadProbeReturn::Drop,
        _ => gst::PadProbeReturn::Ok,
    });
    // PipeWire can hand on a pixel shape of 0/0, which nothing after it can calculate with.
    let square = make("capssetter")?;
    square.set_property("caps", "video/x-raw,pixel-aspect-ratio=1/1".parse::<gst::Caps>().map_err(|e| e.to_string())?);
    let crop = make("videocrop")?;
    // One element for color and size; as two, a window that changed its shape came out stretched.
    let convert = make("videoconvertscale")?;
    set(&convert, "n-threads", 4);
    convert.set_property("add-borders", true);
    let rate = make("videorate")?;
    let (name, format, runs) =
        if plan.format == "mp4" { working_h264().ok_or("This PC has no H.264 encoder.")? } else { ("vp8enc", "I420", "processor") };
    let fixed = caps(&format!("video/x-raw,format={format},framerate={}/1,pixel-aspect-ratio=1/1", plan.fps))?;
    let last = queue("last_video", 0)?;
    let first = queue("first_video", 8)?;
    let enc = if plan.format == "mp4" { h264(name, 12_000, plan.fps)? } else { vp8(plan.fps)? };
    add(&[&src, &wish, &square, &first, &crop, &convert, &rate, &fixed, &last, &enc])?;
    if plan.format == "mp4" {
        let parse = make("h264parse")?;
        // Players that only know ordinary H.264 can't show 4:4:4.
        p.add(&parse).map_err(|e| e.to_string())?;
        gst::Element::link_many([&enc, &parse, &mux]).map_err(|_| "The picture can't be put into an MP4 here.")?;
    } else {
        enc.link(&mux).map_err(|_| "The picture can't be put into a WebM here.")?;
    }
    keep_size(&crop, &fixed, &enc, format, plan.fps, window);

    // Sound
    let mut sounds = vec![];
    if let Some(m) = &plan.mic {
        sounds.push(sound(p, m, "mic", matches!(source, Source::Pretend))?);
    }
    if plan.pc_sound {
        sounds.push(sound(p, "@DEFAULT_MONITOR@", "pc", matches!(source, Source::Pretend))?);
    }
    if !sounds.is_empty() {
        let mix = make("audiomixer")?;
        let convert = make("audioconvert")?;
        let last = queue("last_audio", 0)?;
        let enc = if plan.format == "mp4" {
            ["fdkaacenc", "avenc_aac", "voaacenc", "opusenc"].iter().find_map(|n| make(n).ok()).ok_or("There's no sound encoder on this PC.")?
        } else {
            make("opusenc")?
        };
        set(&enc, "bitrate", 160_000);
        add(&[&mix, &convert, &last, &enc])?;
        let parse = enc.factory().filter(|f| f.name().contains("aac")).map(|_| make("aacparse")).transpose()?;
        match &parse {
            Some(a) => {
                p.add(a).map_err(|e| e.to_string())?;
                gst::Element::link_many([&enc, a, &mux])
            }
            None => enc.link(&mux),
        }
        .map_err(|_| "The sound can't be put into this kind of file here.")?;
        for s in sounds {
            s.link(&mix).map_err(|e| e.to_string())?;
        }
    }
    let nice = match name {
        "vp8enc" => "VP8",
        n if n.starts_with("nv") => "NVENC",
        n if n.starts_with("va") => "VA-API",
        "x264enc" => "x264",
        _ => "OpenH264",
    };
    Ok(format!("{nice}, on the {runs}"))
}

fn queue(name: &str, buffers: u32) -> Result<gst::Element, String> {
    let q = gst::ElementFactory::make("queue").name(name).build().map_err(|e| e.to_string())?;
    q.set_property("max-size-bytes", 0u32);
    q.set_property("max-size-buffers", buffers);
    q.set_property("max-size-time", if buffers == 0 { 3_000_000_000u64 } else { 0 });
    if buffers > 0 {
        // Rather lose a picture than fall behind.
        choose(&q, "leaky", "downstream");
    }
    Ok(q)
}

fn vp8(fps: u32) -> Result<gst::Element, String> {
    let e = make("vp8enc")?;
    set(&e, "deadline", 1);
    set(&e, "cpu-used", 8);
    set(&e, "threads", std::thread::available_parallelism().map_or(2, |n| n.get() as i64).clamp(1, 8));
    set(&e, "keyframe-max-dist", i64::from(fps) * 4);
    set(&e, "min-quantizer", 4);
    set(&e, "max-quantizer", 40);
    set(&e, "static-threshold", 100);
    set(&e, "target-bitrate", 12_000_000);
    Ok(e)
}

/// Left, top, width, height.
type Part = (u32, u32, u32, u32);

/// Which part of the picture is the window. GNOME sends a window in the top left of a sheet as
/// big as the screen, see-through where the window isn't. It also says so in a note, but
/// PipeWire's GStreamer plugin loses that (1.4.11, `dequeue_buffer` in gstpipewiresrc.c).
fn window_part(v: &gst_video::VideoInfo, b: &gst::BufferRef) -> Option<Part> {
    if !v.has_alpha() || v.n_planes() != 1 {
        return None;
    }
    let f = gst_video::VideoFrameRef::from_buffer_ref_readable(b, v).ok()?;
    let (w, h, stride) = (v.width() as usize, v.height() as usize, f.plane_stride()[0] as usize);
    let (step, at) = (v.comp_pstride(3) as usize, v.comp_offset(3));
    let d = f.plane_data(0).ok()?;
    edges(w, h, |x, y| d.get(y * stride + x * step + at).is_some_and(|a| *a > 250))
}

/// The outermost solid pixels; a shadow isn't solid. A few lines are enough, and quick. The
/// corners of a window are round, so not only the first ones.
fn edges(w: usize, h: usize, solid: impl Fn(usize, usize) -> bool) -> Option<Part> {
    let lines = |n: usize| (0..6).map(move |i| 16 << i).chain([2]).filter(move |l| *l < n);
    let left = lines(h).filter_map(|y| (0..w).find(|x| solid(*x, y))).min()?;
    let right = lines(h).filter_map(|y| (0..w).rev().find(|x| solid(*x, y))).max()?;
    let top = lines(w).filter_map(|x| (0..h).find(|y| solid(x, *y))).min()?;
    let down = lines(w).filter_map(|x| (0..h).rev().find(|y| solid(x, *y))).max()?;
    Some((left as u32, top as u32, (right - left) as u32 + 1, (down - top) as u32 + 1))
}

/// The first picture decides the size of the video, because a file can't change it halfway.
/// A window that is made bigger or smaller later is fitted in, with black around it.
fn keep_size(crop: &gst::Element, fixed: &gst::Element, enc: &gst::Element, format: &str, fps: u32, window: bool) {
    let now = Mutex::new(None);
    let (c, fixed, enc, format) = (crop.downgrade(), fixed.downgrade(), enc.downgrade(), format.to_string());
    crop.static_pad("sink").unwrap().add_probe(gst::PadProbeType::BUFFER, move |pad, i| {
        let (Some(b), Some(c)) = (i.buffer(), c.upgrade()) else { return gst::PadProbeReturn::Ok };
        let Some(v) = pad.current_caps().and_then(|c| gst_video::VideoInfo::from_caps(&c).ok()) else { return gst::PadProbeReturn::Ok };
        let part = if window { window_part(&v, b) } else { None };
        let (x, y, w, h) = part.unwrap_or((0, 0, v.width(), v.height()));
        let want = ((x, y, w, h), v.width(), v.height());
        let before = now.lock().unwrap().replace(want);
        if before.is_none() {
            if let (Some(f), Some(e)) = (fixed.upgrade(), enc.upgrade()) {
                settle(&f, &e, &format, (w, h), fps);
            }
        }
        if before != Some(want) {
            c.set_property("left", x as i32);
            c.set_property("top", y as i32);
            c.set_property("right", (v.width() - x - w) as i32);
            c.set_property("bottom", (v.height() - y - h) as i32);
        }
        gst::PadProbeReturn::Ok
    });
}

fn settle(fixed: &gst::Element, enc: &gst::Element, format: &str, (w, h): (u32, u32), fps: u32) {
    let (w, h) = ((w & !1).max(16), (h & !1).max(16));
    // Text on a screen needs more than a film does. 1080p: about 10 Mbit/s.
    let kbps = (i64::from(w) * i64::from(h) * i64::from(fps) / 6200).clamp(2_500, 60_000);
    if enc.has_property("target-bitrate") {
        set(enc, "target-bitrate", kbps * 1000);
    } else {
        set(enc, "bitrate", if enc.factory().is_some_and(|f| f.name() == "openh264enc") { kbps * 1000 } else { kbps });
    }
    let s = format!("video/x-raw,format={format},width={w},height={h},framerate={fps}/1,pixel-aspect-ratio=1/1");
    fixed.set_property("caps", s.parse::<gst::Caps>().unwrap());
}

fn sound(p: &gst::Pipeline, device: &str, name: &str, pretend: bool) -> Result<gst::Element, String> {
    let src = if pretend {
        let s = gst::ElementFactory::make("audiotestsrc").name(name).build().map_err(|e| e.to_string())?;
        s.set_property("is-live", true);
        s
    } else {
        let s = gst::ElementFactory::make("pulsesrc").name(name).build().map_err(|_| "GStreamer can't record sound on this PC.")?;
        s.set_property("device", device);
        s.set_property("do-timestamp", true);
        s
    };
    let (convert, resample) = (make("audioconvert")?, make("audioresample")?);
    let c = caps("audio/x-raw,format=F32LE,rate=48000,channels=2")?;
    let q = queue(&format!("sound_{name}"), 0)?;
    let all = [&src, &convert, &resample, &c, &q];
    p.add_many(all).map_err(|e| e.to_string())?;
    gst::Element::link_many(all).map_err(|e| e.to_string())?;
    Ok(q)
}

pub fn screen(s: &crate::portal::Share) -> Source {
    Source::Screen(s.fd.as_raw_fd(), s.node, s.window)
}

/// Opens the finished file far enough to know what's in it and how long it is.
fn reads_back(file: &Path) -> bool {
    let look = || -> Result<bool, String> {
        let p = gst::Pipeline::new();
        let (src, parse) = (make("filesrc")?, make("parsebin")?);
        src.set_property("location", file.to_string_lossy().as_ref());
        p.add_many([&src, &parse]).map_err(|e| e.to_string())?;
        src.link(&parse).map_err(|e| e.to_string())?;
        let q = p.downgrade();
        parse.connect_pad_added(move |_, pad| {
            // Each track needs its own queue, or the first one holds up the other.
            if let (Some(p), Ok(k), Ok(s)) = (q.upgrade(), make("queue"), make("fakesink")) {
                let _ = p.add_many([&k, &s]);
                let _ = k.link(&s);
                let _ = s.sync_state_with_parent();
                let _ = k.sync_state_with_parent();
                let _ = pad.link(&k.static_pad("sink").unwrap());
            }
        });
        let ok = p.set_state(gst::State::Paused).is_ok()
            && p.bus()
                .unwrap()
                .timed_pop_filtered(gst::ClockTime::from_seconds(30), &[gst::MessageType::AsyncDone, gst::MessageType::Error])
                .is_some_and(|m| m.type_() == gst::MessageType::AsyncDone)
            && p.query_duration::<gst::ClockTime>().is_some_and(|d| d > gst::ClockTime::ZERO);
        let _ = p.set_state(gst::State::Null);
        Ok(ok)
    };
    // Without the parts to look, say nothing.
    look().unwrap_or(true)
}

/// For the self-test: how long a finished file plays.
pub fn plays(file: &Path) -> Result<Duration, String> {
    let p = gst::Pipeline::new();
    let (src, dec) = (make("filesrc")?, make("decodebin")?);
    src.set_property("location", file.to_string_lossy().as_ref());
    p.add_many([&src, &dec]).map_err(|e| e.to_string())?;
    src.link(&dec).map_err(|e| e.to_string())?;
    let q = p.downgrade();
    dec.connect_pad_added(move |_, pad| {
        if let (Some(p), Ok(s)) = (q.upgrade(), make("fakesink")) {
            let _ = p.add(&s);
            let _ = s.sync_state_with_parent();
            let _ = pad.link(&s.static_pad("sink").unwrap());
        }
    });
    let _ = p.set_state(gst::State::Playing);
    let m = p.bus().unwrap().timed_pop_filtered(gst::ClockTime::from_seconds(20), &[gst::MessageType::Eos, gst::MessageType::Error]);
    let long = p.query_duration::<gst::ClockTime>();
    let _ = p.set_state(gst::State::Null);
    match m {
        Some(m) if m.type_() == gst::MessageType::Eos => Ok(long.map_or(Duration::ZERO, Into::into)),
        Some(m) => Err(words(&m)),
        None => Err("it doesn't end".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notices_a_damaged_recording() {
        gst::init().unwrap();
        let d = crate::keep::tests::folder("film");
        let f = d.join("a.webm");
        let r = Recorder::start(Source::Pretend, &Plan { format: "webm", fps: 30, mic: None, pc_sound: true }, &f).unwrap();
        std::thread::sleep(Duration::from_millis(1200));
        r.stop().unwrap();
        assert!(reads_back(&f));
        let mut b = std::fs::read(&f).unwrap();
        b[..400].fill(0);
        std::fs::write(&f, b).unwrap();
        assert!(!reads_back(&f));
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn finds_where_a_window_ends() {
        // 300 x 200 with round corners, 14 pixels in, on a sheet of 800 x 600
        let solid = |x: usize, y: usize| {
            let (x, y) = (x.wrapping_sub(14), y.wrapping_sub(12));
            x < 300 && y < 200 && x + y >= 12 && 299 - x + y >= 12
        };
        assert_eq!(edges(800, 600, solid), Some((14, 12, 300, 200)));
        assert_eq!(edges(800, 600, |_, _| false), None);
        assert_eq!(edges(10, 10, |_, _| true), Some((0, 0, 10, 10)));
    }
}
