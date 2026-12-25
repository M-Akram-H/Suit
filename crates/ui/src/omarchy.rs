//! Omarchy's theme, followed: on an Omarchy desktop, "as the system is" means in the
//! colours of the theme chosen there, and in new ones as soon as another is chosen.
//!
//! Omarchy keeps the current theme's colours in `colors.toml`, a flat list of
//! `name = "#rrggbb"`, in a folder it replaces as a whole when the theme changes. Suit
//! reads that file once a second, on a thread of its own, and redraws only when what it
//! says has changed.

use std::{
    env, fs,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    thread,
    time::Duration,
};

use eframe::egui::{self, Color32};

use crate::theme::Palette;

/// How often the theme's file is looked at.
const EVERY: Duration = Duration::from_secs(1);

/// A theme of Omarchy's, as Suit's window uses it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scheme {
    pub dark: bool,
    pub palette: Palette,
}

/// The file with the current theme's colours, if this is an Omarchy desktop.
pub fn colors_file() -> Option<PathBuf> {
    let home = PathBuf::from(env::var_os("HOME")?);
    // Where Omarchy keeps it, and where it did before version 4.
    [".local/state/omarchy", ".config/omarchy"]
        .iter()
        .map(|folder| home.join(folder).join("current/theme/colors.toml"))
        .find(|file| file.is_file())
}

/// Reads the theme in `file`. `None` if it is not there or lacks what a window needs.
pub fn read(file: &Path) -> Option<Scheme> {
    Scheme::parse(&fs::read_to_string(file).ok()?)
}

impl Scheme {
    /// Reads the text of a `colors.toml`. Only the background and the foreground must be
    /// named; everything else has a stand-in.
    pub fn parse(text: &str) -> Option<Scheme> {
        let value = |name: &str| {
            text.lines().find_map(|line| {
                let (key, value) = line.split_once('=')?;
                if key.trim() != name {
                    return None;
                }
                value.trim().strip_prefix('"')?.split('"').next()
            })
        };
        let color = |name: &str| value(name).and_then(hex);
        let background = color("background")?;
        let foreground = color("foreground")?;
        let dark = match value("mode") {
            Some("light") => false,
            Some("dark") => true,
            _ => luminance(background) < 0.18,
        };
        let accent = color("accent")
            .or_else(|| color("color4"))
            .unwrap_or(foreground);
        let named = |name: &str, old: &str, stand_in: Color32| {
            color(name).or_else(|| color(old)).unwrap_or(stand_in)
        };
        let (red, yellow, green) = (
            named("red", "color1", Color32::from_rgb(0xE0, 0x5A, 0x5A)),
            named("yellow", "color3", Color32::from_rgb(0xC9, 0x93, 0x2B)),
            named("green", "color2", Color32::from_rgb(0x4C, 0xA8, 0x72)),
        );

        // Surfaces are steps between the background and black or the foreground, rather
        // than the theme's own shades: how far those are apart differs from one theme to
        // another, and in some they are too far for words to be read on.
        let shade = |amount: f32| mix(background, Color32::BLACK, amount);
        let step = |amount: f32| mix(background, foreground, amount);
        let panel = background;
        let text = readable(foreground, panel, 7.0);
        let accent = readable(accent, panel, 3.0);
        let accent_bg = mix(background, accent, 0.18);
        let palette = Palette {
            chrome: shade(if dark { 0.22 } else { 0.05 }),
            panel,
            side: shade(if dark { 0.12 } else { 0.02 }),
            backdrop: shade(if dark { 0.34 } else { 0.08 }),
            card: if dark { step(0.035) } else { panel },
            border: step(0.13),
            border_strong: step(0.24),
            text,
            weak: readable(mix(foreground, background, 0.3), panel, 4.5),
            accent,
            accent_bg,
            accent_text: readable(accent, accent_bg, 4.5),
            hover: step(0.07),
            pressed: step(0.13),
            primary: accent,
            on_primary: on(accent, background),
            error: readable(red, panel, 3.0),
            warning: readable(yellow, panel, 3.0),
            success: readable(green, panel, 3.0),
        };
        Some(Scheme { dark, palette })
    }
}

/// `#rrggbb`, or `0xrrggbb` as older themes write it.
fn hex(text: &str) -> Option<Color32> {
    let digits = text.strip_prefix('#').or_else(|| text.strip_prefix("0x"))?;
    if digits.len() != 6 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let number = u32::from_str_radix(digits, 16).ok()?;
    let [_, r, g, b] = number.to_be_bytes();
    Some(Color32::from_rgb(r, g, b))
}

/// `from`, moved `amount` of the way to `to`.
fn mix(from: Color32, to: Color32, amount: f32) -> Color32 {
    let part = |from: u8, to: u8| {
        (f32::from(from) + (f32::from(to) - f32::from(from)) * amount).round() as u8
    };
    Color32::from_rgb(
        part(from.r(), to.r()),
        part(from.g(), to.g()),
        part(from.b(), to.b()),
    )
}

/// The relative luminance of a colour, as WCAG defines it.
fn luminance(color: Color32) -> f32 {
    let linear = |part: u8| {
        let part = f32::from(part) / 255.0;
        match part <= 0.040_45 {
            true => part / 12.92,
            false => ((part + 0.055) / 1.055).powf(2.4),
        }
    };
    0.2126 * linear(color.r()) + 0.7152 * linear(color.g()) + 0.0722 * linear(color.b())
}

/// The WCAG contrast of two colours, from 1 to 21.
fn contrast(a: Color32, b: Color32) -> f32 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// Black or white, whichever stands out more from `behind`.
fn furthest(behind: Color32) -> Color32 {
    match contrast(Color32::WHITE, behind) > contrast(Color32::BLACK, behind) {
        true => Color32::WHITE,
        false => Color32::BLACK,
    }
}

/// `color`, moved towards black or white until it has `least` contrast on `behind`, or
/// as much as there is to be had.
fn readable(color: Color32, behind: Color32, least: f32) -> Color32 {
    let end = furthest(behind);
    (0..=20)
        .map(|step| mix(color, end, step as f32 / 20.0))
        .find(|moved| contrast(*moved, behind) >= least)
        .unwrap_or(end)
}

/// The words on a button filled with `fill`.
fn on(fill: Color32, background: Color32) -> Color32 {
    match contrast(background, fill) >= 4.5 {
        true => background,
        false => furthest(fill),
    }
}

/// The theme's file, watched for as long as this is kept.
pub(crate) struct Watch {
    file: PathBuf,
    now: Arc<Mutex<Option<Scheme>>>,
    watching: bool,
}

impl Watch {
    pub(crate) fn new(file: PathBuf) -> Watch {
        let now = Arc::new(Mutex::new(read(&file)));
        Watch {
            file,
            now,
            watching: false,
        }
    }

    /// The theme as it was last read.
    pub(crate) fn scheme(&self) -> Option<Scheme> {
        *self.now.lock().unwrap_or_else(|held| held.into_inner())
    }

    /// Starts watching, asking `ctx` for a new picture when the theme changes. The first
    /// call does it; the rest do nothing.
    pub(crate) fn start(&mut self, ctx: &egui::Context) {
        if self.watching {
            return;
        }
        self.watching = true;
        let (file, ctx) = (self.file.clone(), ctx.clone());
        let now = Arc::downgrade(&self.now);
        thread::spawn(move || {
            loop {
                thread::sleep(EVERY);
                let Some(now) = now.upgrade() else { return };
                // While Omarchy swaps the folder the file is briefly not there: the
                // colours stay until there are new ones.
                let Some(read) = read(&file) else { continue };
                let mut now = now.lock().unwrap_or_else(|held| held.into_inner());
                if *now != Some(read) {
                    *now = Some(read);
                    ctx.request_repaint();
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DARK: &str = "mode = \"dark\"\naccent = \"#7aa2f7\"\nbackground = \"#1a1b26\"\n\
                        foreground = \"#a9b1d6\"\nred = \"#f7768e\"\n";
    const LIGHT: &str = "accent = \"#6e6e6e\"\nbackground = \"#ffffff\"\n\
                         foreground = \"#000000\"\nlighter_background = \"#c0c0c0\"\n";

    fn readable_everywhere(scheme: Scheme) {
        let p = scheme.palette;
        for behind in [p.panel, p.side, p.card, p.chrome] {
            assert!(contrast(p.text, behind) >= 4.5, "text on {behind:?}");
            assert!(contrast(p.weak, behind) >= 3.0, "weak on {behind:?}");
        }
        assert!(contrast(p.on_primary, p.primary) >= 4.5);
        assert!(contrast(p.accent_text, p.accent_bg) >= 4.5);
        assert!(contrast(p.error, p.panel) >= 3.0);
    }

    #[test]
    fn a_theme_is_read_and_its_words_can_be_read() {
        let dark = Scheme::parse(DARK).unwrap();
        assert!(dark.dark);
        assert_eq!(dark.palette.panel, Color32::from_rgb(0x1A, 0x1B, 0x26));
        readable_everywhere(dark);
        // With no mode named, the background says which it is.
        let light = Scheme::parse(LIGHT).unwrap();
        assert!(!light.dark);
        readable_everywhere(light);
    }

    #[test]
    fn what_is_not_a_theme_is_none() {
        assert_eq!(Scheme::parse(""), None);
        assert_eq!(Scheme::parse("background = \"#000000\""), None);
        assert_eq!(hex("#12345"), None);
        assert_eq!(hex("#1234é"), None);
        assert_eq!(hex("0x1a1b26"), Some(Color32::from_rgb(0x1A, 0x1B, 0x26)));
    }

    /// Every theme on this computer, where it is an Omarchy one.
    #[test]
    fn the_themes_omarchy_comes_with_can_be_read() {
        let Ok(themes) = fs::read_dir("/usr/share/omarchy/themes") else {
            return;
        };
        for theme in themes.flatten() {
            let file = theme.path().join("colors.toml");
            if let Some(scheme) = read(&file) {
                readable_everywhere(scheme);
            }
        }
    }
}
