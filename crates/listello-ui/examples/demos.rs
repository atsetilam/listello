//! Draw the README's animations, with no Touch Bar attached.
//!
//! ```text
//! cargo run --release -p listello-ui --example demos -- docs/demo [name ...]
//! ```
//!
//! Every strip here is drawn by the code that draws the real one: a [`Shell`] on a shipped
//! layout, fed the messages the agent would send and the touches a finger would make, one frame
//! at a time. Each touch names the [`Action`] it must cause, so a demo that no longer matches
//! what listello does stops with an error instead of showing something untrue.
//!
//! Added around the strip: the grey surround, the pale circle where the finger is, and the Fn
//! key. The windows, folders and pictures are made up. The app icons are KDE's Breeze, read
//! from this machine's `/usr/share/icons`, and Dolphin's own. Needs ffmpeg.

use cairo::{Context, Format, ImageSurface, LinearGradient};
use librsvg_rebind::prelude::*;
use listello_protocol::{
    AgentToCore, AppId, BatteryState, FolderState, InputEvent, Touch, TouchPhase, WindowId,
    WindowInfo,
};
use listello_surface::{packaged, raster, Color, DrawCmd, Point, Size, TextStyle};
use listello_ui::{Action, IconKey, Shell, Theme, UiConfig};
use std::collections::HashMap;
use std::f64::consts::{PI, TAU};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::rc::Rc;

const PANEL: Size = Size::new(2008, 60);
const FPS: u32 = 50;
const ICON: u32 = 40;
/// How much finer than the panel the pictures are drawn, so that close-ups stay sharp.
const FINE: u32 = 2;

const FILES: &str = "org.kde.dolphin";
const WEB: &str = "org.kde.falkon";
const TERM: &str = "org.kde.konsole";
const EDIT: &str = "org.kde.kate";
const PHOTOS: &str = "org.kde.gwenview";
const MUSIC: &str = "org.kde.elisa";

const APPS: [(&str, &str); 6] = [
    (FILES, "hicolor/scalable/apps/org.kde.dolphin"),
    (WEB, "breeze/apps/48/falkon"),
    (TERM, "breeze/apps/48/utilities-terminal"),
    (EDIT, "breeze/apps/48/kate"),
    (PHOTOS, "breeze/apps/48/gwenview"),
    (MUSIC, "breeze/apps/48/elisa"),
];

/// Something that happens in a demo.
enum Do {
    /// Touch here for this many seconds; what listello must do in answer.
    Tap(f64, f64, fn(&Action) -> bool),
    /// Touch here long enough to bring up the window's controls.
    Hold(f64),
    Fn(bool),
    Launch(&'static str),
    Windows(Vec<WindowInfo>),
    TrashEmpty(bool),
}

struct Demo {
    name: &'static str,
    layout: String,
    /// The part of the strip shown, in panel pixels: left edge and width.
    crop: (f64, f64),
    /// Width of the picture.
    out_width: i32,
    fn_key: bool,
    seconds: f64,
    windows: Vec<WindowInfo>,
    script: Vec<(f64, Do)>,
}

fn win(id: u64, app: &str, title: &str, active: bool) -> WindowInfo {
    WindowInfo {
        id: WindowId(id),
        app_id: AppId::new(app),
        title: title.into(),
        active,
        minimized: false,
    }
}

/// The made-up desktop: `active` is the window in front, `extra` one more window.
fn desk(active: u64, extra: Option<WindowInfo>) -> Vec<WindowInfo> {
    let mut all = vec![
        win(1, WEB, "Recipes — Falkon", false),
        win(2, TERM, "~ : fish — Konsole", false),
        win(3, PHOTOS, "Sunset.jpg — Gwenview", false),
        win(4, PHOTOS, "Waves.mp4 — Gwenview", false),
        win(5, PHOTOS, "Hills.jpg — Gwenview", false),
    ];
    all.extend(extra);
    for w in &mut all {
        w.active = w.id.0 == active;
    }
    all
}

/// The same with more photos open, so that a close-up of their row shows two whole.
fn photos() -> Vec<WindowInfo> {
    let mut all = desk(4, None);
    for (id, name) in [
        (5, "Hills"),
        (6, "Lake"),
        (7, "Snow"),
        (8, "Harbour"),
        (10, "Garden"),
        (11, "Bridge"),
    ] {
        all.retain(|w| w.id.0 != id);
        let title = format!("{name}.jpg — Gwenview");
        all.push(win(id, PHOTOS, &title, false));
    }
    all
}

/// The shipped layout with these apps pinned.
fn layout(pins: &[&str]) -> String {
    let pinned = format!("pinned = {pins:?}");
    let text = include_str!("../../../share/listello/config.toml");
    let out = text.replacen("pinned = [\"org.kde.dolphin\"]", &pinned, 1);
    assert!(out.contains(&pinned), "the shipped layout pins Dolphin");
    out
}

/// The middle of the Dock's `n`th tile, counting from 0, with no divider before it.
fn tile(n: u32) -> f64 {
    40.0 + 92.0 * n as f64
}

fn demos() -> Vec<Demo> {
    let six = [FILES, WEB, TERM, EDIT, PHOTOS, MUSIC];
    let music = || Some(win(9, MUSIC, "Elisa", false));
    let launch: fn(&Action) -> bool = |a| matches!(a, Action::Launch(_));
    let activate: fn(&Action) -> bool = |a| matches!(a, Action::Activate(_));
    let open: fn(&Action) -> bool = |a| matches!(a, Action::OpenPath(_));
    let key: fn(&Action) -> bool = |a| matches!(a, Action::KeysUp(_));
    let close: fn(&Action) -> bool = |a| {
        matches!(
            a,
            Action::Window(_, listello_protocol::WindowCommand::Close)
        )
    };
    // The row of windows opens inside the shell, which reports nothing.
    let row: fn(&Action) -> bool = |_| false;
    // The first light of the controls beside tile `n`.
    let light = |n: u32| tile(n) + 40.0 + 14.0 + 16.0;

    let folders = {
        // The same widgets with a narrower Dock, so that Dolphin is beside the folders.
        let text = layout(&[WEB, TERM, FILES]);
        let narrow = text.replacen("flex = 1.0", "width = 270.0", 1);
        assert_ne!(text, narrow);
        narrow
    };
    let folder = |n: f64| 270.0 + 12.0 + 12.0 + 2.0 + 46.0 + 92.0 * n;

    vec![
        Demo {
            name: "strip",
            layout: layout(&six),
            crop: (0.0, 2008.0),
            out_width: 2040,
            fn_key: false,
            seconds: 13.0,
            windows: desk(4, None),
            script: vec![
                (0.9, Do::Tap(tile(5), 0.14, launch)),
                (1.1, Do::Launch(MUSIC)),
                (2.6, Do::Windows(desk(9, music()))),
                (4.1, Do::Tap(tile(4), 0.14, row)),
                (6.5, Do::Tap(790.0, 0.14, activate)),
                (6.65, Do::Windows(desk(4, music()))),
                (7.8, Do::Fn(true)),
                (9.4, Do::Fn(false)),
                (10.2, Do::Hold(tile(5))),
                (11.8, Do::Tap(light(5), 0.14, close)),
                (12.0, Do::Windows(desk(4, None))),
            ],
        },
        Demo {
            name: "launch",
            layout: layout(&six),
            crop: (0.0, 560.0),
            out_width: 1200,
            fn_key: false,
            seconds: 5.2,
            windows: desk(1, None),
            script: vec![
                (0.7, Do::Tap(tile(5), 0.14, launch)),
                (0.9, Do::Launch(MUSIC)),
                (2.4, Do::Windows(desk(9, music()))),
                (4.8, Do::Windows(desk(1, None))),
            ],
        },
        Demo {
            name: "windows",
            layout: layout(&six),
            crop: (0.0, 676.0),
            out_width: 1200,
            fn_key: false,
            seconds: 6.4,
            windows: photos(),
            script: vec![
                (0.8, Do::Tap(tile(4), 0.14, row)),
                (4.6, Do::Tap(570.0, 0.14, activate)),
                (4.75, Do::Windows(photos())),
            ],
        },
        Demo {
            name: "folders",
            layout: folders,
            crop: (0.0, 576.0),
            out_width: 1200,
            fn_key: false,
            seconds: 6.0,
            windows: desk(1, None),
            script: vec![
                (0.8, Do::Tap(folder(1.0), 0.16, open)),
                (
                    1.3,
                    Do::Windows(desk(8, Some(win(8, FILES, "Downloads — Dolphin", false)))),
                ),
                (3.0, Do::TrashEmpty(false)),
                (5.4, Do::TrashEmpty(true)),
                (5.4, Do::Windows(desk(1, None))),
            ],
        },
        Demo {
            name: "controls",
            layout: layout(&six),
            crop: (f64::NAN, 740.0),
            out_width: 1200,
            fn_key: false,
            seconds: 5.0,
            windows: desk(1, None),
            script: vec![
                (0.7, Do::Tap(4.5, 0.16, key)),
                (1.05, Do::Tap(4.5, 0.16, key)),
                (1.4, Do::Tap(4.5, 0.16, key)),
                (2.5, Do::Tap(7.5, 0.16, key)),
                (2.85, Do::Tap(7.5, 0.16, key)),
                (3.8, Do::Tap(5.5, 0.2, key)),
            ],
        },
        Demo {
            name: "fn",
            layout: layout(&six),
            crop: (0.0, 666.0),
            out_width: 1200,
            fn_key: true,
            seconds: 4.4,
            windows: desk(1, None),
            script: vec![(1.2, Do::Fn(true)), (3.2, Do::Fn(false))],
        },
        Demo {
            name: "hold",
            layout: layout(&[FILES, WEB]),
            crop: (0.0, 560.0),
            out_width: 1200,
            fn_key: false,
            seconds: 5.6,
            windows: vec![
                win(1, WEB, "Recipes — Falkon", true),
                win(2, TERM, "~ : fish — Konsole", false),
            ],
            script: vec![
                (0.8, Do::Hold(tile(2) + 2.0)),
                (3.4, Do::Tap(light(2) + 2.0, 0.14, close)),
                (
                    3.6,
                    Do::Windows(vec![win(1, WEB, "Recipes — Falkon", true)]),
                ),
                (
                    5.3,
                    Do::Windows(vec![
                        win(1, WEB, "Recipes — Falkon", true),
                        win(2, TERM, "~ : fish — Konsole", false),
                    ]),
                ),
            ],
        },
    ]
}

fn theme() -> Theme {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fonts/Inter-Regular.ttf");
    let face = freetype::Library::init()
        .and_then(|lib| lib.new_face(path, 0))
        .expect("the test font loads");
    let font = cairo::FontFace::create_from_ft(&face).expect("cairo accepts the test font");
    // What listello-core's `build_theme` builds.
    Theme {
        text: TextStyle::new(Rc::new(font), 23.0),
        background: Color::BLACK,
        foreground: Color::WHITE,
        button: Color::grey(0.2),
        button_pressed: Color::grey(0.4),
        accent: Color::rgb(0.3, 0.85, 0.4),
        corner_radius: 8.0,
    }
}

fn svg(path: &Path, px: u32) -> ImageSurface {
    let handle = librsvg_rebind::Handle::from_file(path.to_str().expect("a UTF-8 path"))
        .ok()
        .unwrap_or_else(|| panic!("no icon at {}", path.display()));
    let image = ImageSurface::create(Format::ARgb32, px as i32, px as i32).unwrap();
    let c = Context::new(&image).unwrap();
    let view = librsvg_rebind::Rectangle::new(0.0, 0.0, px as f64, px as f64);
    handle.render_document(&c, &view).expect("the icon draws");
    drop(c);
    image
}

/// A made-up window's contents, `w` by `h`: the band the row of windows shows.
fn picture(id: u64, w: i32, h: i32, t: f64) -> ImageSurface {
    let image = ImageSurface::create(Format::ARgb32, w, h).unwrap();
    let c = Context::new(&image).unwrap();
    let (w, h) = (w as f64, h as f64);
    let sky = |stops: &[(f64, (f64, f64, f64))]| {
        let g = LinearGradient::new(0.0, 0.0, 0.0, h);
        for (at, (r, g_, b)) in stops {
            g.add_color_stop_rgb(*at, *r, *g_, *b);
        }
        c.set_source(&g).unwrap();
        c.paint().unwrap();
    };
    let ridge = |base: f64, height: f64, waves: f64, shift: f64, rgb: (f64, f64, f64)| {
        c.move_to(0.0, h);
        let mut x = 0.0;
        while x <= w {
            let a = x / w * TAU * waves + shift;
            let y = base + height * (0.6 * a.sin() + 0.4 * (a * 2.3 + 1.0).sin());
            c.line_to(x, y * h);
            x += 2.0;
        }
        c.line_to(w, h);
        c.close_path();
        c.set_source_rgb(rgb.0, rgb.1, rgb.2);
        c.fill().unwrap();
    };
    match id {
        3 => {
            sky(&[
                (0.0, (0.45, 0.2, 0.55)),
                (0.5, (0.98, 0.45, 0.35)),
                (1.0, (1.0, 0.8, 0.4)),
            ]);
            c.arc(w * 0.72, h * 0.62, h * 0.28, 0.0, TAU);
            c.set_source_rgb(1.0, 0.93, 0.65);
            c.fill().unwrap();
            ridge(0.82, 0.1, 1.5, 0.4, (0.3, 0.1, 0.32));
        }
        4 => {
            // The film: one whole turn of the waves every two seconds.
            let turn = t / 2.0 * TAU;
            sky(&[(0.0, (0.55, 0.85, 1.0)), (1.0, (0.85, 0.97, 1.0))]);
            ridge(0.42, 0.1, 2.0, turn, (0.2, 0.65, 0.85));
            ridge(0.6, 0.12, 1.6, 1.5 - turn, (0.1, 0.48, 0.75));
            ridge(0.8, 0.1, 2.4, 3.0 + turn, (0.05, 0.3, 0.58));
        }
        _ => {
            sky(&[(0.0, (0.5, 0.78, 0.95)), (1.0, (0.95, 0.95, 0.8))]);
            ridge(0.45, 0.14, 1.3, 2.0, (0.45, 0.68, 0.5));
            ridge(0.62, 0.14, 1.8, 0.3, (0.28, 0.56, 0.32));
            ridge(0.85, 0.1, 1.1, 4.0, (0.13, 0.4, 0.22));
        }
    }
    drop(c);
    image
}

fn rgba(image: &mut ImageSurface) -> Vec<u8> {
    let data = image.data().unwrap();
    data.as_chunks::<4>()
        .0
        .iter()
        .flat_map(|p| [p[2], p[1], p[0], p[3]])
        .collect()
}

/// Smooth start and stop between 0 and 1.
fn ease(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn rounded(c: &Context, x: f64, y: f64, w: f64, h: f64, r: f64) {
    c.new_sub_path();
    c.arc(x + w - r, y + r, r, -PI / 2.0, 0.0);
    c.arc(x + w - r, y + h - r, r, 0.0, PI / 2.0);
    c.arc(x + r, y + h - r, r, PI / 2.0, PI);
    c.arc(x + r, y + r, r, PI, PI * 1.5);
    c.close_path();
}

struct Press {
    down: f64,
    up: f64,
    x: f64,
    expect: Option<fn(&Action) -> bool>,
}

/// Where the finger is at `t` and how strongly to draw it: it fades in over its target, slides
/// to the next one when that comes soon, and fades out otherwise.
fn finger(presses: &[Press], t: f64) -> Option<(f64, f64, bool)> {
    const IN: f64 = 0.35;
    const OUT: f64 = 0.3;
    for (i, p) in presses.iter().enumerate() {
        let near_prev = i > 0 && p.down - presses[i - 1].up < 1.0;
        if t >= p.down && t <= p.up {
            return Some((p.x, 1.0, true));
        }
        if t < p.down {
            if near_prev && t > presses[i - 1].up {
                let prev = &presses[i - 1];
                let k = ease((t - prev.up) / (p.down - prev.up));
                return Some((prev.x + (p.x - prev.x) * k, 1.0, false));
            }
            if !near_prev && t > p.down - IN {
                return Some((p.x, ease((t - (p.down - IN)) / IN), false));
            }
        }
        let near_next = presses.get(i + 1).is_some_and(|n| n.down - p.up < 1.0);
        if t > p.up && t < p.up + OUT && !near_next {
            return Some((p.x, 1.0 - ease((t - p.up) / OUT), false));
        }
    }
    None
}

fn run(cmd: &mut Command) {
    let status = cmd.status().expect("ffmpeg starts");
    assert!(status.success(), "ffmpeg failed: {cmd:?}");
}

fn draw(mut demo: Demo, dir: &Path) {
    let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
    let share = root.join("share/listello");
    let cfg = UiConfig::parse(&demo.layout).expect("the layout parses");
    let now = chrono::DateTime::parse_from_rfc3339("2026-11-14T10:24:00+01:00").unwrap();
    let mut shell = Shell::new(&cfg, theme(), now);

    // The strip's own pictures, and a finer copy of each to draw in its place.
    let mut fine: HashMap<usize, ImageSurface> = HashMap::new();
    let id = |s: &ImageSurface| s.to_raw_none() as usize;
    for (name, image) in packaged::load_icons(&share, &cfg.icon_names()) {
        let file = share.join(format!("{}.svg", name.replace('-', "_")));
        fine.insert(id(&image), svg(&file, ICON * FINE));
        shell.state_mut().icons.insert(IconKey::Named(name), image);
    }
    shell.set_agent_connected(true);
    for (app, name) in APPS {
        let file = PathBuf::from(format!("/usr/share/icons/{name}.svg"));
        let image = svg(&file, ICON);
        fine.insert(id(&image), svg(&file, ICON * FINE));
        let key = IconKey::App(AppId::new(app));
        shell.state_mut().icons.insert(key, image);
    }
    shell.apply_agent(&AgentToCore::Windows(demo.windows.clone()));
    shell.apply_agent(&AgentToCore::Battery(Some(BatteryState {
        charge: 0.84,
        charging: false,
        time_remaining_secs: None,
    })));
    let trash = |empty| {
        AgentToCore::Folder(FolderState {
            key: "trash".into(),
            empty,
        })
    };
    shell.apply_agent(&trash(demo.name == "folders"));

    // The control centre is found, not assumed: its buttons are the script's units.
    let mut unit: Box<dyn Fn(f64) -> f64> = Box::new(|x| x);
    if demo.crop.0.is_nan() {
        let r = shell.widget_rects(PANEL)[3];
        assert_eq!(r.width, demo.crop.1);
        demo.crop.0 = r.x;
        unit = Box::new(move |n| r.x + r.width / 8.0 * n);
    }

    let mut presses = Vec::new();
    for (t, what) in &demo.script {
        match what {
            Do::Tap(x, secs, expect) => presses.push(Press {
                down: *t,
                up: t + secs,
                x: unit(*x),
                expect: Some(*expect),
            }),
            Do::Hold(x) => presses.push(Press {
                down: *t,
                up: t + 0.75,
                x: unit(*x),
                expect: None,
            }),
            _ => {}
        }
    }

    // Margins in panel pixels, so a close-up's surround is in proportion.
    let scale = demo.out_width as f64 / (demo.crop.1 + 2.0 * margin(&demo));
    let m = margin(&demo);
    let below = if demo.fn_key { 74.0 } else { m };
    let (w, h) = (
        demo.out_width,
        (((60.0 + m + below) * scale / 2.0).round() * 2.0) as i32,
    );

    let tmp = dir.join(format!(".{}.mkv", demo.name));
    let mut ff = Command::new("ffmpeg")
        .args(["-y", "-loglevel", "error", "-f", "rawvideo"])
        .args(["-pix_fmt", "bgra", "-s", &format!("{w}x{h}")])
        .args(["-r", &FPS.to_string(), "-i", "-", "-c:v", "ffv1"])
        .args(["-threads", "2", "-pix_fmt", "bgra"])
        .arg(&tmp)
        .stdin(Stdio::piped())
        .spawn()
        .expect("ffmpeg starts");
    let mut pipe = ff.stdin.take().unwrap();

    let dt = 1.0 / FPS as f64;
    let frames = (demo.seconds * FPS as f64).round() as u32;
    // Script times land on the nearest frame.
    let on = |n: u32, at: f64| (at * FPS as f64).round() as u32 == n;
    let mut wanted: Option<listello_protocol::CoreToAgent> = None;
    let mut fn_down = 0.0;
    for n in 0..frames {
        let t = n as f64 * dt;
        for p in &presses {
            let mut touch = |phase| {
                let touch = Touch {
                    slot: 0,
                    phase,
                    x: p.x,
                    y: 30.0,
                };
                shell.handle_input(InputEvent::Touch(touch), PANEL)
            };
            if on(n, p.down) {
                touch(TouchPhase::Down);
            }
            if on(n, p.up) {
                let got = touch(TouchPhase::Up);
                let ok = match p.expect {
                    None => shell.state().controls.is_some(),
                    Some(f) => {
                        got.iter().any(f)
                            || (got.is_empty() && !f(&Action::None) && {
                                shell.state().expanded.is_some()
                            })
                    }
                };
                assert!(ok, "{}: unexpected answer at {t:.2}s: {got:?}", demo.name);
            }
        }
        for (at, what) in &demo.script {
            if !on(n, *at) {
                continue;
            }
            match what {
                Do::Fn(pressed) => {
                    shell.handle_input(InputEvent::FnKey { pressed: *pressed }, PANEL);
                }
                Do::Launch(app) => shell.apply_agent(&AgentToCore::LaunchStarted {
                    app_id: AppId::new(*app),
                }),
                Do::Windows(list) => {
                    shell.state_mut().expanded = None;
                    shell.apply_agent(&AgentToCore::Windows(list.clone()));
                }
                Do::TrashEmpty(empty) => shell.apply_agent(&trash(*empty)),
                Do::Tap(..) | Do::Hold(_) => {}
            }
        }
        if let Some(request) = shell.preview_request(PANEL) {
            wanted = Some(request);
        }
        // Ten pictures a second at most, as the live previews are.
        if let Some(listello_protocol::CoreToAgent::WatchPreviews {
            windows,
            height_px,
            max_width_px,
            ..
        }) = &wanted
        {
            for win in windows {
                let film = (t * 10.0).floor() / 10.0;
                let (pw, ph) = (*max_width_px as i32, *height_px as i32);
                let mut small = picture(win.0, pw, ph, film);
                let image =
                    listello_protocol::Icon::new(*max_width_px, *height_px, rgba(&mut small));
                shell.apply_agent(&AgentToCore::Preview { id: *win, image });
                if let Some(shown) = shell.state().previews.get(win) {
                    let f = FINE as i32;
                    fine.insert(id(shown), picture(win.0, pw * f, ph * f, film));
                }
            }
        }

        let mut commands = shell.frame(PANEL).commands;
        for cmd in &mut commands {
            if let DrawCmd::Image { image, .. } = cmd {
                if let Some(better) = fine.get(&id(image)) {
                    *image = better.clone();
                }
            }
        }

        let mut image = ImageSurface::create(Format::ARgb32, w, h).unwrap();
        {
            let c = Context::new(&image).unwrap();
            c.scale(scale, scale);
            c.set_source_rgb(0.21, 0.21, 0.225);
            c.paint().unwrap();

            c.save().unwrap();
            c.translate(m, m);
            c.set_source_rgb(0.0, 0.0, 0.0);
            rounded(&c, -4.0, -3.0, demo.crop.1 + 8.0, 66.0, 7.0);
            c.fill_preserve().unwrap();
            c.clip();
            c.save().unwrap();
            c.rectangle(0.0, 0.0, demo.crop.1, 60.0);
            c.clip();
            c.translate(-demo.crop.0, 0.0);
            raster::rasterize(&c, &commands).unwrap();
            c.restore().unwrap();
            if let Some((x, strength, down)) = finger(&presses, t) {
                let at = Point::new(x - demo.crop.0, 32.0);
                let r = if down { 20.0 } else { 24.0 };
                c.new_path();
                c.arc(at.x, at.y, r, 0.0, TAU);
                c.set_source_rgba(1.0, 1.0, 1.0, strength * if down { 0.5 } else { 0.28 });
                c.fill_preserve().unwrap();
                c.set_source_rgba(1.0, 1.0, 1.0, strength * 0.75);
                c.set_line_width(1.5);
                c.stroke().unwrap();
            }
            c.restore().unwrap();

            if demo.fn_key {
                let target = if shell.state().fn_held { 1.0 } else { 0.0 };
                fn_down += (target - fn_down) * 0.26;
                let (x, y) = (m, m + 60.0 + 14.0 + 2.0 * fn_down);
                let g = 0.09 + 0.2 * fn_down;
                rounded(&c, x, y, 62.0, 48.0, 7.0);
                c.set_source_rgb(g, g, g * 1.04);
                c.fill().unwrap();
                let th = theme();
                c.set_font_face(&th.text.font);
                c.set_font_size(18.0);
                c.set_source_rgb(0.95, 0.95, 0.95);
                c.move_to(x + 11.0, y + 37.0);
                c.show_text("fn").unwrap();
            }
        }
        pipe.write_all(&image.data().unwrap()).unwrap();
        shell.advance(dt);
    }
    drop(pipe);
    assert!(ff.wait().unwrap().success(), "ffmpeg failed");

    // One palette for the whole animation, then only what changes from frame to frame. The
    // pictures are opaque on purpose: with see-through corners every frame has to be stored
    // whole, and the files come out ten times larger.
    let palette = dir.join(format!(".{}.png", demo.name));
    let quiet = ["-y", "-loglevel", "error", "-threads", "2", "-i"];
    run(Command::new("ffmpeg")
        .args(quiet)
        .arg(&tmp)
        .args([
            "-vf",
            "format=rgb24,palettegen=stats_mode=full:reserve_transparent=1",
        ])
        .args(["-update", "1", "-frames:v", "1"])
        .arg(&palette));
    run(Command::new("ffmpeg")
        .args(quiet)
        .arg(&tmp)
        .arg("-i")
        .arg(&palette)
        .args([
            "-lavfi",
            "[0:v]format=rgb24[v];[v][1:v]paletteuse=dither=bayer:bayer_scale=5:diff_mode=rectangle",
        ])
        .args(["-loop", "0"])
        .arg(dir.join(format!("{}.gif", demo.name))));
    std::fs::remove_file(&palette).unwrap();
    std::fs::remove_file(&tmp).unwrap();
    println!("{}: {w}x{h}, {frames} frames", demo.name);
}

fn margin(demo: &Demo) -> f64 {
    if demo.crop.1 > 1500.0 {
        16.0
    } else {
        20.0
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let dir = PathBuf::from(args.next().expect("where to put the animations"));
    let only: Vec<String> = args.collect();
    std::fs::create_dir_all(&dir).expect("the directory can be made");
    // One thread each: cairo fonts are not shared between threads, so each builds its own.
    let names: Vec<&str> = demos().iter().map(|d| d.name).collect();
    std::thread::scope(|s| {
        for name in names {
            if !only.is_empty() && !only.iter().any(|o| o == name) {
                continue;
            }
            let dir = &dir;
            s.spawn(move || {
                let demo = demos().into_iter().find(|d| d.name == name).unwrap();
                draw(demo, dir);
            });
        }
    });
}
