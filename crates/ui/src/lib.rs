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
mod library;
mod objects;
pub mod omarchy;
mod orders;
mod palette;
mod present;
mod problems;
mod properties;
mod recover;
mod settings;
mod slides;
mod stage;
mod steps;
mod style;
pub mod theme;
mod updates;

pub use bar::Mode;
pub use orders::{Order, Standing};

use std::{
    path::PathBuf,
    sync::{Arc, OnceLock, mpsc::Receiver},
};

use eframe::egui;
use suit_core::{Command, VarId};
use suit_engine::{
    PresentOptions, Session,
    library::Library,
    recovery::{Keeper, LeftBehind, left_behind},
};
use suit_render::Sidecar;

use crate::{
    bar::{AfterDiscard, Dialog},
    canvas::Cached,
    library::{LibraryView, Pictures},
    palette::Palette,
    present::Presenting,
    settings::{Preferences, Recent},
    stage::Stage,
};

/// How narrow and how wide the side panels can be dragged: the slides on the left, the
/// steps and properties on the right. Narrower, their contents no longer fit; wider,
/// too little is left of the canvas in the smallest window.
const SLIDES_WIDTHS: std::ops::RangeInclusive<f32> = 196.0..=320.0;
const STEPS_WIDTHS: std::ops::RangeInclusive<f32> = 340.0..=500.0;

pub struct SuitApp {
    /// What the window was last named.
    window_title: String,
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
    /// The website made last, to be looked at.
    made_website: Option<exports::Made>,
    /// What the website of a deck was last made with, and where it went: offered again for
    /// that deck until Suit closes. Its password is never written down.
    website_choices: Option<(PathBuf, exports::WebsiteForm)>,
    /// The step that was copied, to be pasted.
    clipboard: Option<Command>,
    /// The decks opened lately, if they are remembered (they are not in the tests).
    recent: Option<Recent>,
    /// What keeps a copy of the deck while it has unsaved changes, if one is kept.
    keeper: Option<Keeper>,
    /// What Suits that ended without closing left, still to be offered back.
    left_behind: Vec<LeftBehind>,
    /// What the window is for at the moment: building, the slideshow, exporting.
    mode: Mode,
    /// Light, dark, or as the system is.
    theme: theme::Choice,
    /// The desktop's theme, watched, where it is Omarchy.
    omarchy: Option<omarchy::Watch>,
    /// The theme of the desktop's the window is drawn in, if it is.
    followed: Option<omarchy::Scheme>,
    /// Whether the look has been put into the window's context yet.
    looks_installed: bool,
    /// Where the person's choices are kept, if they are (they are not in the tests).
    preferences: Option<Preferences>,
    /// Whether the list of problems is shown: as asked, or else whenever there are some.
    problems_open: Option<bool>,
    /// The command search, while it is open.
    palette: Option<Palette>,
    /// The selection the steps list last scrolled to, so that it scrolls once when the
    /// selection changes, and not while someone scrolls it.
    scrolled_to: Option<(usize, Option<usize>)>,
    /// Pieces and templates: Suit's own, and the person's if they are kept somewhere.
    pub library: Library,
    /// The library, while it is open.
    library_view: Option<LibraryView>,
    library_pictures: Pictures,
    /// Decks the system asks Suit to open while it runs, if it can.
    inbox: Option<Receiver<PathBuf>>,
    /// The deck asked for last, while unsaved changes are asked about.
    asked: Option<PathBuf>,
    /// Updating Suit itself, where it is offered (it is not in the tests).
    updates: Option<updates::Updates>,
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
            window_title: String::new(),
            settled: 0,
            website: None,
            made_website: None,
            website_choices: None,
            clipboard: None,
            recent: None,
            keeper: None,
            left_behind: Vec::new(),
            mode: Mode::default(),
            theme: theme::Choice::default(),
            omarchy: None,
            followed: None,
            looks_installed: false,
            preferences: None,
            problems_open: None,
            palette: None,
            scrolled_to: None,
            library: Library::builtin(),
            library_view: None,
            library_pictures: Pictures::default(),
            inbox: None,
            asked: None,
            updates: None,
        }
    }

    /// Opens the decks that come from `inbox`, as if chosen with Open…: on a Mac, those
    /// opened from the Finder, also the one Suit was started for.
    pub fn opening_files_from(mut self, inbox: Receiver<PathBuf>) -> SuitApp {
        self.inbox = Some(inbox);
        self
    }

    /// Opens the deck the system asked for last, unless it is open already or Suit is
    /// presenting. Before the first preview, the deck Suit started with is not shown at all.
    fn take_asked(&mut self, ctx: &egui::Context) {
        if self.presenting.is_some() || self.dialog.is_some() {
            return;
        }
        let Some(deck) = self
            .inbox
            .as_ref()
            .and_then(|inbox| inbox.try_iter().last())
        else {
            return;
        };
        let open = self
            .session
            .path
            .as_deref()
            .and_then(|open| open.canonicalize().ok());
        if open.is_some() && open == deck.canonicalize().ok() {
            return;
        }
        self.asked = Some(deck);
        self.leave(AfterDiscard::Asked, ctx);
    }

    /// Keeps the person's own pieces and templates in `folder`, besides Suit's.
    pub fn keeping_library_in(mut self, folder: PathBuf) -> SuitApp {
        self.library = Library::with_folder(&folder);
        self
    }

    /// Starts by saying `notice` along the bottom: what went wrong before the window
    /// opened, such as a file that was to be opened and is not a deck.
    pub fn with_notice(mut self, notice: String) -> SuitApp {
        self.notice = Some(notice);
        self
    }

    /// Starts with the library open, finding what `typed` is about (for the tests).
    pub fn with_library_open(mut self, typed: &str) -> SuitApp {
        self.library_view = Some(LibraryView::finding(typed));
        self
    }

    /// Keeps the person's choices, such as the theme, in `file`, and starts with them.
    pub fn keeping_preferences_in(mut self, file: PathBuf) -> SuitApp {
        let preferences = Preferences::kept_in(file);
        self.theme = preferences.theme();
        self.preferences = Some(preferences);
        self
    }

    /// Starts in the theme `choice`, and keeps it as the person's choice.
    pub fn with_theme(mut self, choice: theme::Choice) -> SuitApp {
        self.theme = choice;
        if let Some(preferences) = &mut self.preferences {
            preferences.set_theme(choice);
        }
        self
    }

    /// Takes "as the system is" to mean in the colours of the Omarchy theme whose
    /// `colors.toml` is `file`, and follows it as it changes.
    pub fn following_omarchy(mut self, file: PathBuf) -> SuitApp {
        self.omarchy = Some(omarchy::Watch::new(file));
        self
    }

    /// Puts the colours chosen into `ctx`.
    fn apply_look(&mut self, ctx: &egui::Context) {
        self.followed = self.desktop_scheme();
        match self.followed {
            Some(scheme) => theme::follow(ctx, &scheme),
            None => {
                theme::unfollow(ctx);
                self.theme.apply(ctx);
            }
        }
    }

    /// The desktop's theme, if the window is to be drawn in it.
    fn desktop_scheme(&self) -> Option<omarchy::Scheme> {
        self.omarchy
            .as_ref()
            .filter(|_| self.theme == theme::Choice::System)
            .and_then(omarchy::Watch::scheme)
    }

    /// Draws the window in `choice` from now on, and remembers it.
    pub(crate) fn set_theme(&mut self, choice: theme::Choice, ctx: &egui::Context) {
        self.theme = choice;
        self.apply_look(ctx);
        if let Some(preferences) = &mut self.preferences {
            preferences.set_theme(choice);
        }
    }

    /// How many problems the deck has, Manim stopping on it included.
    pub(crate) fn problem_count(&self) -> usize {
        let stopped = matches!(self.session.preview, suit_engine::Preview::Failed(_));
        self.session.problems().count() + usize::from(stopped)
    }

    /// Whether the list of problems is shown.
    pub(crate) fn problems_shown(&self) -> bool {
        self.problems_open.unwrap_or(self.problem_count() > 0)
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

    /// Puts Suit's look into `ctx`: its faces, its icons, and both its themes. The window
    /// does this by itself on its first frame.
    pub fn install_fonts(ctx: &egui::Context) {
        theme::install(ctx);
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

    /// Names the window after its deck, for the Dock, the taskbar and the list of windows.
    fn name_window(&mut self, ctx: &egui::Context) {
        let title = format!("{} — Suit", self.session.title());
        if self.window_title != title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.window_title = title;
        }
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
        self.take_asked(ui.ctx());
        if !self.looks_installed {
            // Faces put into egui count from the next frame: this one draws nothing.
            self.looks_installed = true;
            theme::install(ui.ctx());
            self.apply_look(ui.ctx());
            ui.ctx().request_repaint();
            return;
        }
        if let Some(watch) = &mut self.omarchy {
            watch.start(ui.ctx());
        }
        if self.followed != self.desktop_scheme() {
            self.apply_look(ui.ctx());
        }
        self.attach_preview(ui.ctx());
        self.name_window(ui.ctx());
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

        let p = theme::of(ui);
        let plain = |fill: egui::Color32, x: i8, y: i8| {
            egui::Frame::new()
                .fill(fill)
                .inner_margin(egui::Margin::symmetric(x, y))
        };
        egui::Panel::top("tabs")
            // Room above the tab, and none below: it runs into the row under it.
            .frame(plain(p.chrome, 8, 0).inner_margin(egui::Margin {
                left: 8,
                right: 8,
                top: 6,
                bottom: 0,
            }))
            .show_separator_line(false)
            .show(ui, |ui| self.tabs_row(ui));
        egui::Panel::top("modes")
            .frame(plain(p.panel, 8, 2))
            .show(ui, |ui| self.modes_row(ui));
        egui::Panel::top("ribbon")
            .frame(plain(p.panel, 8, 4))
            .show(ui, |ui| self.ribbon(ui));
        self.follow_updates(ui.ctx());
        let ctx = ui.ctx().clone();
        self.update_strip(&ctx, ui);
        egui::Panel::bottom("status")
            .frame(plain(p.chrome, 8, 0))
            .show(ui, |ui| self.status_bar(ui));
        if self.problems_shown() {
            egui::Panel::bottom("problems")
                .frame(plain(p.panel, 14, 8))
                .resizable(true)
                .default_size(120.0)
                .show(ui, |ui| self.problems(ui));
        }
        egui::Panel::left("slides")
            .frame(plain(p.side, 10, 10))
            .resizable(true)
            .default_size(214.0)
            .size_range(SLIDES_WIDTHS)
            .show(ui, |ui| self.slides(ui));
        egui::Panel::right("steps")
            .frame(plain(p.panel, 0, 0))
            .resizable(true)
            .default_size(390.0)
            .size_range(STEPS_WIDTHS)
            .show(ui, |ui| {
                egui::Panel::bottom("properties")
                    .frame(plain(p.panel, 14, 10))
                    .resizable(true)
                    .default_size(380.0)
                    .show(ui, |ui| self.properties(ui));
                egui::CentralPanel::default()
                    .frame(plain(p.panel, 14, 10))
                    .show(ui, |ui| self.steps(ui));
            });
        egui::CentralPanel::default()
            .frame(plain(p.backdrop, 0, 0))
            .show(ui, |ui| self.stage(ui));
        self.palette(ui.ctx());
        self.library(ui.ctx());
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
        if chord(Modifiers::COMMAND, Key::K) {
            self.open_palette();
        }
        // The rest are plain keys, which belong to a text field while one is being typed in.
        if ctx.text_edit_focused()
            || self.dialog.is_some()
            || self.grouping.is_some()
            || self.palette.is_some()
            || self.library_view.is_some()
        {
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
