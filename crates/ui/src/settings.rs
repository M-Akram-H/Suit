//! The deck's own settings, in a window of their own; and the decks opened lately.

use std::{
    fs,
    path::{Path, PathBuf},
};

use eframe::egui::{self, Align2, RichText};
use suit_core::{DeckConfig, Rgba, Time};

use crate::{SuitApp, exports::Answer};

/// The sizes offered by name. Any other can be typed.
const SIZES: [(u32, u32, &str); 7] = [
    (1920, 1080, "16:9, full HD"),
    (1280, 720, "16:9, HD"),
    (3840, 2160, "16:9, 4K"),
    (1920, 1200, "16:10"),
    (1440, 1080, "4:3"),
    (1080, 1080, "square"),
    (1080, 1920, "9:16, upright"),
];

/// The frame rates offered. Any other can be typed.
const RATES: [u32; 5] = [60, 50, 30, 25, 24];

/// The smallest and the largest side a deck can have, in pixels.
const SIDES: std::ops::RangeInclusive<u32> = 160..=7680;

/// The deck's settings while they are being changed in their window.
#[derive(Clone, PartialEq)]
pub struct DeckForm {
    width: u32,
    height: u32,
    fps: u32,
    background: [u8; 3],
    /// The hold after every slide, in seconds.
    gap: f64,
    gap_on_loops: bool,
}

impl DeckForm {
    pub fn of(config: &DeckConfig) -> DeckForm {
        let [r, g, b, _] = config.background.0;
        DeckForm {
            width: config.width,
            height: config.height,
            fps: config.fps,
            background: [r, g, b],
            gap: config.gap.secs(),
            gap_on_loops: config.gap_on_loops,
        }
    }

    /// Writes the settings into `config`. A side is made even: video has no odd sizes.
    fn apply(&self, config: &mut DeckConfig) {
        let even = |side: u32| (side.clamp(*SIDES.start(), *SIDES.end()) / 2) * 2;
        let [r, g, b] = self.background;
        config.width = even(self.width);
        config.height = even(self.height);
        config.fps = self.fps.clamp(1, 240);
        config.background = Rgba::rgb(r, g, b);
        config.gap = Time::from_secs(self.gap.clamp(0.0, 60.0));
        config.gap_on_loops = self.gap_on_loops;
    }
}

impl SuitApp {
    /// The window for the deck's settings. Returns what was answered.
    pub(crate) fn deck_form(&mut self, ctx: &egui::Context, form: &mut DeckForm) -> Answer {
        let mut answer = Answer::Pending;
        egui::Window::new("Deck settings")
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.strong("Size of the picture");
                for (width, height, called) in SIZES {
                    let chosen = (form.width, form.height) == (width, height);
                    if ui
                        .radio(chosen, format!("{width}×{height}  ·  {called}"))
                        .clicked()
                    {
                        (form.width, form.height) = (width, height);
                    }
                }
                ui.horizontal(|ui| {
                    ui.label("or");
                    ui.add(egui::DragValue::new(&mut form.width).range(SIDES).speed(2));
                    ui.label("×");
                    ui.add(egui::DragValue::new(&mut form.height).range(SIDES).speed(2));
                    ui.label("pixels");
                });
                let wide = 8.0 * f64::from(form.width) / f64::from(form.height.max(1));
                ui.weak(format!(
                    "The slide is always 8 units high. At this shape it is {wide:.2} units \
                     wide: what is placed further out than {:.2} cannot be seen.",
                    wide / 2.0
                ));
                ui.add_space(8.0);

                ui.strong("Pictures a second");
                ui.horizontal(|ui| {
                    for rate in RATES {
                        ui.radio_value(&mut form.fps, rate, rate.to_string());
                    }
                    ui.label("or");
                    ui.add(egui::DragValue::new(&mut form.fps).range(1..=240));
                });
                ui.weak("Fewer render sooner; 60 moves most smoothly.");
                ui.add_space(8.0);

                ui.strong("Background");
                ui.horizontal(|ui| {
                    ui.color_edit_button_srgb(&mut form.background);
                    if ui.button("Black").clicked() {
                        form.background = [0, 0, 0];
                    }
                    if ui.button("White").clicked() {
                        form.background = [255, 255, 255];
                    }
                    let [r, g, b] = form.background;
                    ui.weak(Rgba::rgb(r, g, b).hex_rgb());
                });
                ui.weak(
                    "Manim's objects are white unless they are given a colour: on a light \
                     background, give them one.",
                );
                ui.add_space(8.0);

                ui.strong("At the end of a slide");
                ui.horizontal(|ui| {
                    ui.label("hold for");
                    ui.add(
                        egui::DragValue::new(&mut form.gap)
                            .range(0.0..=60.0)
                            .speed(0.05)
                            .fixed_decimals(2)
                            .suffix(" s"),
                    );
                })
                .response
                .on_hover_text(
                    "So that a slide rests on the picture after its last animation has \
                     finished. 0 for none.",
                );
                ui.checkbox(&mut form.gap_on_loops, "Looping slides too");

                ui.add_space(10.0);
                let unchanged = *form == DeckForm::of(&self.session.deck.config);
                ui.horizontal(|ui| {
                    let apply = egui::Button::new(RichText::new("Apply").strong());
                    if ui.add_enabled(!unchanged, apply).clicked() {
                        answer = Answer::Export;
                    }
                    if ui.button("Cancel").clicked() {
                        answer = Answer::Cancelled;
                    }
                });
                if ui.input(|input| input.key_pressed(egui::Key::Escape)) {
                    answer = Answer::Cancelled;
                }
            });
        if let Answer::Export = answer {
            self.session.edit_config(|config| form.apply(config));
        }
        answer
    }
}

/// The decks opened or saved lately, newest first, kept in a file from one run of Suit to
/// the next.
pub struct Recent {
    file: PathBuf,
    decks: Vec<PathBuf>,
}

/// How many decks are remembered.
const REMEMBERED: usize = 8;

impl Recent {
    /// Reads the list kept in `file`. A file that is not there, or not a list, is an
    /// empty list.
    pub fn kept_in(file: PathBuf) -> Recent {
        let decks = fs::read_to_string(&file)
            .ok()
            .and_then(|text| serde_json::from_str::<Vec<PathBuf>>(&text).ok())
            .unwrap_or_default();
        Recent { file, decks }
    }

    /// The decks that are still where they were, newest first.
    pub fn decks(&self) -> Vec<&Path> {
        let there = |deck: &&PathBuf| deck.is_file();
        self.decks
            .iter()
            .filter(there)
            .map(PathBuf::as_path)
            .collect()
    }

    /// Puts `deck` at the head of the list and writes the list down.
    pub fn note(&mut self, deck: &Path) {
        let whole = std::path::absolute(deck).unwrap_or_else(|_| deck.to_path_buf());
        self.decks.retain(|known| *known != whole);
        self.decks.insert(0, whole);
        self.decks.truncate(REMEMBERED);
        self.write();
    }

    /// Takes `deck` off the list: it could not be opened.
    pub fn forget(&mut self, deck: &Path) {
        self.decks.retain(|known| known != deck);
        self.write();
    }

    fn write(&self) {
        // Not being able to remember is no reason to bother anyone.
        if let Some(folder) = self.file.parent() {
            let _ = fs::create_dir_all(folder);
        }
        if let Ok(text) = serde_json::to_string_pretty(&self.decks) {
            let _ = suit_engine::recovery::write_safely(&self.file, text.as_bytes());
        }
    }
}

/// The person's own choices, kept from one run of Suit to the next.
pub struct Preferences {
    file: PathBuf,
    kept: Kept,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Kept {
    #[serde(default)]
    theme: crate::theme::Choice,
    /// Whether Suit asks once a day for a newer version of itself.
    #[serde(default = "yes")]
    check_updates: bool,
}

impl Default for Kept {
    fn default() -> Kept {
        Kept {
            theme: crate::theme::Choice::default(),
            check_updates: true,
        }
    }
}

fn yes() -> bool {
    true
}

impl Preferences {
    /// Reads the choices kept in `file`. A file that is not there, or cannot be read, is
    /// no choices made yet.
    pub fn kept_in(file: PathBuf) -> Preferences {
        let kept = fs::read_to_string(&file)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        Preferences { file, kept }
    }

    pub fn theme(&self) -> crate::theme::Choice {
        self.kept.theme
    }

    pub fn set_theme(&mut self, theme: crate::theme::Choice) {
        self.kept.theme = theme;
        self.write();
    }

    pub fn check_updates(&self) -> bool {
        self.kept.check_updates
    }

    pub fn set_check_updates(&mut self, on: bool) {
        self.kept.check_updates = on;
        self.write();
    }

    fn write(&self) {
        if let Some(folder) = self.file.parent() {
            let _ = fs::create_dir_all(folder);
        }
        if let Ok(text) = serde_json::to_string_pretty(&self.kept) {
            let _ = suit_engine::recovery::write_safely(&self.file, text.as_bytes());
        }
    }
}
