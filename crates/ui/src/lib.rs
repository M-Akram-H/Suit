//! The editor's window, drawn with egui: slides on the left, the canvas in the middle, the
//! selected slide's steps and their properties on the right, problems along the bottom.
//!
//! Nothing here changes the deck directly. Every edit is a call into the engine's
//! [`Session`], which is what makes all of them undoable.

mod bar;
mod canvas;
mod editors;
mod exports;
mod files;
mod present;
mod problems;
mod properties;
mod recover;
mod settings;
mod slides;
mod stage;
mod steps;
mod style;

use std::{
    path::PathBuf,
    sync::{Arc, OnceLock},
};

use eframe::egui;
use suit_core::{Command, VarId};
use suit_engine::{
    PresentOptions, Session,
    recovery::{Keeper, LeftBehind, left_behind},
};
use suit_render::Sidecar;

use crate::{bar::Dialog, canvas::Cached, present::Presenting, settings::Recent, stage::Stage};

pub struct SuitApp {
    pub session: Session,
    /// Where Python is, if previews are wanted. `None` leaves the canvas empty (tests).
    sidecar: Option<Sidecar>,
    /// Whether `session` has had its preview attached yet.
    previewing: bool,
    stage: Stage,
    /// Set while the deck is being presented full screen instead of edited.
    presenting: Option<Presenting>,
    /// How presentations are run.
    pub present_options: PresentOptions,
    /// Whether the window with the notes is shown while presenting.
    pub notes_shown: bool,
    /// Start presenting with the first frame, and close the window when that is over.
    present_at_start: bool,
    /// Whether that start has happened.
    presented_at_start: bool,
    thumbnails: Vec<Cached<(u64, [u32; 2])>>,
    /// The object last clicked on the canvas.
    pub picked: Option<VarId>,
    /// The objects picked along with it, by clicking them with Shift held.
    pub picked_too: Vec<VarId>,
    /// The object `picked_too` goes with; picking another one starts afresh.
    picked_with: Option<VarId>,
    /// The outcome of the last action in the bar.
    notice: Option<String>,
    /// When the preview now being waited for was first seen to be on its way.
    asking_since: Option<f64>,
    dialog: Option<Dialog>,
    /// While a group is being put together: what has been ticked so far.
    grouping: Option<Vec<VarId>>,
    /// Set once the window may close whatever state the deck is in.
    leaving: bool,
    screenshot: Option<PathBuf>,
    /// Frames drawn since the preview arrived; a screenshot waits for a few.
    settled: u32,
    /// The website being made, if one is.
    website: Option<suit_engine::Job>,
    /// The folder of the website made last, to be looked at.
    made_website: Option<PathBuf>,
    /// The step that was copied, to be pasted.
    clipboard: Option<Command>,
    /// The decks opened lately, if they are remembered (they are not in the tests).
    recent: Option<Recent>,
    /// What keeps a copy of the deck while it has unsaved changes, if one is kept.
    keeper: Option<Keeper>,
    /// What Suits that ended without closing left, still to be offered back.
    left_behind: Vec<LeftBehind>,
}

impl SuitApp {
    pub fn new(session: Session, sidecar: Option<Sidecar>) -> SuitApp {
        SuitApp {
            session,
            sidecar,
            previewing: false,
            stage: Stage::default(),
            presenting: None,
            present_options: PresentOptions::default(),
            notes_shown: false,
            present_at_start: false,
            presented_at_start: false,
            thumbnails: Vec::new(),
            picked: None,
            picked_too: Vec::new(),
            picked_with: None,
            notice: None,
            asking_since: None,
            dialog: None,
            grouping: None,
            leaving: false,
            screenshot: None,
            settled: 0,
            website: None,
            made_website: None,
            clipboard: None,
            recent: None,
            keeper: None,
            left_behind: Vec::new(),
        }
    }

    /// Keeps a copy of the deck in `folder` while it has unsaved changes, so that a crash
    /// or a power cut loses nothing; and offers back what Suits that ended without
    /// closing left there.
    pub fn recovering_in(mut self, folder: PathBuf) -> SuitApp {
        self.left_behind = left_behind(&folder);
        match Keeper::start(&folder) {
            Ok(keeper) => self.keeper = Some(keeper),
            Err(problem) => eprintln!(
                "suit: no copies of unsaved work can be kept in {}: {problem}",
                folder.display()
            ),
        }
        self
    }

    /// Remembers the decks that are opened and saved in `file`, and offers them under
    /// File → Open recent.
    pub fn remembering_decks_in(mut self, file: PathBuf) -> SuitApp {
        self.recent = Some(Recent::kept_in(file));
        self.note_recent();
        self
    }

    /// Puts the open deck's file at the head of the decks opened lately.
    pub(crate) fn note_recent(&mut self) {
        if let (Some(recent), Some(path)) = (&mut self.recent, &self.session.path) {
            recent.note(path);
        }
    }

    /// Saves a picture of the window to `path` once the preview is ready, then closes it.
    pub fn with_screenshot(mut self, path: Option<PathBuf>) -> SuitApp {
        self.screenshot = path;
        self
    }

    /// The picture Suit's windows carry: a suit covered in formulas. `None` if it cannot
    /// be read, which is no reason not to open a window.
    pub fn icon() -> Option<Arc<egui::IconData>> {
        static ICON: OnceLock<Option<Arc<egui::IconData>>> = OnceLock::new();
        let read = || eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png"));
        ICON.get_or_init(|| read().ok().map(Arc::new)).clone()
    }

    /// The monospace font has the arrows and symbols the proportional one lacks.
    pub fn install_fonts(ctx: &egui::Context) {
        let mut fonts = egui::FontDefinitions::default();
        if let Some(proportional) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
            proportional.push("Hack".to_owned());
        }
        ctx.set_fonts(fonts);
    }

    /// Replaces the open deck, starting its preview.
    fn open(&mut self, session: Session, ctx: &egui::Context) {
        self.session = session;
        self.previewing = false;
        self.attach_preview(ctx);
        self.picked = None;
        self.stage = Stage::default();
        // A step copied from the deck before means that deck's objects.
        self.clipboard = None;
        self.note_recent();
    }

    fn attach_preview(&mut self, ctx: &egui::Context) {
        if self.previewing {
            return;
        }
        self.previewing = true;
        if let Some(sidecar) = self.sidecar.clone() {
            let ctx = ctx.clone();
            let session = std::mem::replace(&mut self.session, Session::blank());
            self.session = session.with_preview(sidecar, move || ctx.request_repaint());
        }
    }

    /// Draws the whole window into `ui` and handles what the user did.
    pub fn show(&mut self, ui: &mut egui::Ui) {
        self.attach_preview(ui.ctx());
        if let Some(wait) = self.session.tick() {
            ui.ctx().request_repaint_after(wait);
        }
        self.take_screenshot(ui.ctx());
        if let Some(keeper) = &mut self.keeper
            && let Some(wait) = keeper.keep(&self.session)
        {
            ui.ctx().request_repaint_after(wait);
        }
        self.closing(ui.ctx());
        if self.present_at_start && !self.presented_at_start {
            self.presented_at_start = true;
            self.start_presenting(ui.ctx());
        }
        // Presenting takes the whole window, and every key means something else there.
        if self.presenting.is_some() {
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE)
                .show(ui, |ui| self.present(ui));
            return;
        }
        self.keys(ui.ctx());

        egui::Panel::top("bar").show(ui, |ui| self.bar(ui));
        egui::Panel::bottom("problems")
            .resizable(true)
            .default_size(110.0)
            .show(ui, |ui| self.problems(ui));
        egui::Panel::left("slides")
            .resizable(true)
            .default_size(208.0)
            .show(ui, |ui| self.slides(ui));
        egui::Panel::right("steps")
            .resizable(true)
            .default_size(380.0)
            .show(ui, |ui| {
                egui::Panel::bottom("properties")
                    .resizable(true)
                    .default_size(380.0)
                    .show(ui, |ui| self.properties(ui));
                egui::CentralPanel::default().show(ui, |ui| self.steps(ui));
            });
        egui::CentralPanel::default().show(ui, |ui| self.stage(ui));
        self.dialogs(ui.ctx());
        self.grouping(ui.ctx());
        self.recover(ui.ctx());
    }

    fn keys(&mut self, ctx: &egui::Context) {
        use egui::{Key, Modifiers};
        let chord = |modifiers, key| ctx.input_mut(|input| input.consume_key(modifiers, key));
        if chord(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z) || chord(Modifiers::COMMAND, Key::Y)
        {
            self.session.redo();
        } else if chord(Modifiers::COMMAND, Key::Z) {
            self.session.undo();
        }
        if chord(Modifiers::COMMAND, Key::S) {
            self.save();
        }
        // The rest are plain keys, which belong to a text field while one is being typed in.
        if ctx.text_edit_focused() || self.dialog.is_some() || self.grouping.is_some() {
            return;
        }
        self.copy_and_paste(ctx);
        let pressed = |key| ctx.input(|input| input.key_pressed(key));
        if pressed(Key::ArrowDown) {
            self.session.step_selection(true);
        }
        if pressed(Key::ArrowUp) {
            self.session.step_selection(false);
        }
        if pressed(Key::PageDown) {
            self.session.select(self.session.slide + 1, None);
        }
        if pressed(Key::PageUp) {
            self.session
                .select(self.session.slide.saturating_sub(1), None);
        }
        if pressed(Key::Delete) || pressed(Key::Backspace) {
            self.session.delete_step();
        }
        if pressed(Key::Space) {
            self.toggle_playing();
        }
        if pressed(Key::Escape) {
            self.stop_playing();
        }
        if pressed(Key::F5) {
            self.start_presenting(ctx);
        }
    }

    /// Ctrl+C, Ctrl+X and Ctrl+V, which the system hands over as "copy", "cut" and
    /// "paste": of the selected step.
    fn copy_and_paste(&mut self, ctx: &egui::Context) {
        use egui::Event;
        let (copy, cut, paste) = ctx.input(|input| {
            let asked = |wanted: fn(&Event) -> bool| input.events.iter().any(wanted);
            (
                asked(|event| matches!(event, Event::Copy)),
                asked(|event| matches!(event, Event::Cut)),
                asked(|event| matches!(event, Event::Paste(_))),
            )
        });
        if copy || cut {
            self.copy_step(ctx);
        }
        if cut && self.clipboard.is_some() {
            self.session.delete_step();
        }
        if paste {
            self.paste_step();
        }
    }

    /// Takes a copy of the selected step, to be pasted. The step as text goes to the
    /// system's clipboard, for pasting into anything else.
    pub(crate) fn copy_step(&mut self, ctx: &egui::Context) {
        let Some(command) = self.session.copy_step() else {
            return;
        };
        let pretty = suit_codegen::pretty::Pretty {
            deck: &self.session.deck,
            sig: &self.session.sig,
        };
        ctx.copy_text(pretty.command(&command));
        self.clipboard = Some(command);
    }

    /// Puts the step that was copied after the selected one.
    pub(crate) fn paste_step(&mut self) {
        if let Some(command) = self.clipboard.clone() {
            self.session.paste_step(&command);
        }
    }

    /// With a screenshot requested: once the preview has arrived and been drawn, saves a
    /// picture of the window and closes it.
    fn take_screenshot(&mut self, ctx: &egui::Context) {
        let Some(path) = &self.screenshot else { return };
        let taken = ctx.input(|input| {
            input.events.iter().find_map(|event| match event {
                egui::Event::Screenshot { image, .. } => Some(image.clone()),
                _ => None,
            })
        });
        if let Some(image) = taken {
            let [width, height] = image.size.map(|side| side as u32);
            let saved = tiny_skia::IntSize::from_wh(width, height)
                .and_then(|size| tiny_skia::Pixmap::from_vec(image.as_raw().to_vec(), size))
                .map(|pixmap| pixmap.save_png(path));
            match saved {
                Some(Ok(())) => println!("saved {}", path.display()),
                _ => eprintln!("suit: could not save {}", path.display()),
            }
            self.screenshot = None;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        if self.session.preview != suit_engine::Preview::Running {
            self.settled += 1;
            if self.settled == 4 {
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
            }
        }
        ctx.request_repaint();
    }
}

impl eframe::App for SuitApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }
}
