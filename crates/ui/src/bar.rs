//! The bar along the top: files, undo, export, and what the preview is doing.

use std::path::PathBuf;

use eframe::egui::{self, Align, Align2, Layout, RichText};
use suit_engine::{Preview, Session};

use crate::{
    SuitApp,
    exports::{self, PdfForm, WebsiteForm},
    files::{Answer, Browser, Purpose},
    library::LibraryView,
    settings::DeckForm,
    style,
    theme::{self, icon},
};

/// What the window is for at the moment, chosen in the row under the deck's tab: each has
/// its own row of tools.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    /// Putting objects on slides and saying what happens to them.
    #[default]
    Build,
    /// How the deck is presented.
    Slideshow,
    /// The deck as a PDF, a website or Python.
    Export,
}

impl Mode {
    pub fn label(self) -> &'static str {
        match self {
            Mode::Build => "Build",
            Mode::Slideshow => "Slideshow",
            Mode::Export => "Export",
        }
    }

    fn hover(self) -> &'static str {
        match self {
            Mode::Build => "Put objects on the slides and say what happens to them",
            Mode::Slideshow => "How the presentation runs",
            Mode::Export => "The deck as a PDF, a website to put online, or Python",
        }
    }
}

/// How many seconds Manim is waited for before a way to stop it is offered.
const PATIENCE: f64 = 4.0;

/// A question the bar is waiting on.
pub enum Dialog {
    /// Asking for the file to open.
    Open(Browser),
    /// Asking where to save, and what to go on with once that is done.
    SaveAs {
        browser: Browser,
        then: Option<AfterDiscard>,
    },
    /// Asking for the picture a new object is to show.
    Picture(Browser),
    /// Asking whether unsaved changes may be thrown away, before doing `then`.
    Discard { then: AfterDiscard },
    /// Asking how to make a PDF of the deck.
    Pdf(PdfForm),
    /// Asking how to make a website of the deck.
    Website(WebsiteForm),
    /// Changing the deck's own settings.
    Deck(DeckForm),
}

/// What was about to happen when unsaved changes got in the way.
#[derive(Clone, Copy)]
pub enum AfterDiscard {
    New,
    Open,
    /// Open one of the decks opened lately: its place in that list.
    Recent(usize),
    Sample,
    /// Start a new deck from the template at this place in the library.
    Template(usize),
    /// Open the deck the system asked Suit to open (a Mac's Finder does so while Suit
    /// runs): the one kept in `SuitApp::asked`.
    Asked,
    Quit,
    /// Install the update to Suit that has been downloaded, and start again.
    Update,
}

/// How high the deck's tab is, and with it the strip it is in.
const TAB: f32 = 28.0;

impl SuitApp {
    /// The strip along the very top: Suit, the open deck as a tab, and the theme.
    pub(crate) fn tabs_row(&mut self, ui: &mut egui::Ui) {
        let p = theme::of(ui);
        ui.horizontal(|ui| {
            ui.set_height(TAB);
            ui.add_space(4.0);
            ui.label(theme::glyph(icon::PRESENTATION).size(18.0).color(p.accent));
            ui.label(theme::medium("Suit").size(14.5).color(p.text));
            ui.add_space(10.0);
            // The deck, as a tab that sits on the row below it.
            let unsaved = self.session.is_dirty();
            let title = self.session.title();
            egui::Frame::new()
                .fill(p.panel)
                .corner_radius(egui::CornerRadius {
                    nw: 9,
                    ne: 9,
                    sw: 0,
                    se: 0,
                })
                .inner_margin(egui::Margin::symmetric(10, 3))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(theme::glyph(icon::FILE_TEXT).color(p.accent));
                        ui.label(RichText::new(&title).color(p.text));
                        if unsaved {
                            ui.label(RichText::new("●").size(9.0).color(p.weak))
                                .on_hover_text("Changes that are not saved yet");
                        }
                    });
                });
            // Only a plus, in a quiet colour and with no pill until the pointer is on it.
            // The pill is always there, only unseen at rest: a button that gains its frame
            // under the pointer is padded differently, and its plus moves.
            let new = ui
                .scope(|ui| {
                    let rest = &mut ui.visuals_mut().widgets.inactive;
                    rest.weak_bg_fill = egui::Color32::TRANSPARENT;
                    rest.bg_stroke.color = egui::Color32::TRANSPARENT;
                    let plus = egui::Button::new(theme::glyph(icon::PLUS).color(p.weak))
                        .min_size(egui::vec2(24.0, 24.0));
                    ui.add(plus)
                })
                .inner
                .on_hover_text("Start a new, empty deck");
            theme::name(&new, true, "New");
            if new.clicked() {
                self.leave(AfterDiscard::New, ui.ctx());
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(6.0);
                let next = self.theme.next();
                let shown =
                    theme::icon_button(ui, self.theme.icon(), "Theme").on_hover_text(format!(
                        "Now: {}. Click for: {}.",
                        self.describe_theme(self.theme),
                        self.describe_theme(next)
                    ));
                if shown.clicked() {
                    self.set_theme(next, ui.ctx());
                }
            });
        });
    }

    /// What a choice of theme comes to here.
    fn describe_theme(&self, choice: theme::Choice) -> &'static str {
        match choice {
            theme::Choice::System if self.omarchy.is_some() => "As the Omarchy theme is",
            choice => choice.describe(),
        }
    }

    /// The row under it: the menu, what the window is for now, the search, and the
    /// buttons that are always wanted.
    pub(crate) fn modes_row(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.set_height(36.0);
            ui.add_space(4.0);
            theme::menu(ui, icon::LIST, "Menu", |ui| self.file_menu(ui))
                .response
                .on_hover_text("Decks, saving, the deck's settings, and exports");
            ui.add_space(14.0);
            for mode in [Mode::Build, Mode::Slideshow, Mode::Export] {
                if theme::tab(ui, mode.label(), self.mode == mode)
                    .on_hover_text(mode.hover())
                    .clicked()
                {
                    self.mode = mode;
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(6.0);
                if theme::primary(
                    ui,
                    icon::PLAY,
                    "Present",
                    "Show the slides full screen, starting with this one (F5)",
                )
                .clicked()
                {
                    self.start_presenting(ui.ctx());
                }
                ui.add_space(4.0);
                if theme::icon_button(ui, icon::FLOPPY_DISK, "Save the deck")
                    .on_hover_text("Save (Ctrl+S)")
                    .clicked()
                {
                    self.save();
                }
                let undo = self.session.can_undo().map(str::to_owned);
                let redo = self.session.can_redo().map(str::to_owned);
                let hint = |what: &Option<String>, verb: &str| match what {
                    Some(label) => format!("{verb}: {label}"),
                    None => format!("Nothing to {}", verb.to_lowercase()),
                };
                if theme::icon_button_enabled(ui, redo.is_some(), icon::ARROW_U_UP_RIGHT, "Redo")
                    .on_hover_text(hint(&redo, "Redo"))
                    .on_disabled_hover_text(hint(&redo, "Redo"))
                    .clicked()
                {
                    self.session.redo();
                }
                if theme::icon_button_enabled(ui, undo.is_some(), icon::ARROW_U_UP_LEFT, "Undo")
                    .on_hover_text(hint(&undo, "Undo"))
                    .on_disabled_hover_text(hint(&undo, "Undo"))
                    .clicked()
                {
                    self.session.undo();
                }
                ui.add_space(8.0);
                let keys = if cfg!(target_os = "macos") {
                    "⌘K"
                } else {
                    "Ctrl K"
                };
                let room = (ui.available_width() - 20.0).clamp(160.0, 300.0);
                if theme::search_pill(ui, room, "Find tools and commands", keys).clicked() {
                    self.open_palette();
                }
            });
        });
    }

    /// The tools of the mode the window is in, under the row of modes.
    pub(crate) fn ribbon(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.set_min_height(34.0);
            ui.add_space(4.0);
            match self.mode {
                Mode::Build => self.add_tools(ui),
                Mode::Slideshow => self.slideshow_tools(ui),
                Mode::Export => self.export_tools(ui),
            }
        });
    }

    /// What is in the menu: decks, saving, and the deck's own settings.
    fn file_menu(&mut self, ui: &mut egui::Ui) {
        if theme::menu_item(ui, icon::FILE_PLUS, "New deck").clicked() {
            self.leave(AfterDiscard::New, ui.ctx());
        }
        if theme::menu_item(ui, icon::CARDS, "New from a template…").clicked() {
            self.open_library(LibraryView::decks());
        }
        if theme::menu_item(ui, icon::FOLDER_OPEN, "Open…").clicked() {
            self.leave(AfterDiscard::Open, ui.ctx());
        }
        let lately: Vec<PathBuf> = self
            .recent
            .iter()
            .flat_map(|recent| recent.decks())
            .map(PathBuf::from)
            .collect();
        ui.add_enabled_ui(!lately.is_empty(), |ui| {
            theme::menu(ui, icon::CLOCK_COUNTER_CLOCKWISE, "Open recent", |ui| {
                for (place, deck) in lately.iter().enumerate() {
                    let name = deck.file_name().unwrap_or_default().to_string_lossy();
                    if ui
                        .button(name)
                        .on_hover_text(deck.display().to_string())
                        .clicked()
                    {
                        self.leave(AfterDiscard::Recent(place), ui.ctx());
                        ui.close();
                    }
                }
            });
        });
        if theme::menu_item(ui, icon::SPARKLE, "Open the sample deck").clicked() {
            self.leave(AfterDiscard::Sample, ui.ctx());
        }
        ui.separator();
        if theme::menu_item(ui, icon::FLOPPY_DISK, "Save").clicked() {
            self.save();
        }
        if theme::menu_item(ui, icon::FLOPPY_DISK_BACK, "Save as…").clicked() {
            self.ask_where_to_save(None);
        }
        ui.separator();
        if theme::menu_item(ui, icon::BOOKS, "Library…").clicked() {
            self.open_library(LibraryView::default());
        }
        if theme::menu_item(ui, icon::SLIDERS_HORIZONTAL, "Deck settings…")
            .on_hover_text(
                "The size of the picture, how many pictures a second, the background, and \
                 the hold at the end of a slide",
            )
            .clicked()
        {
            self.dialog = Some(Dialog::Deck(DeckForm::of(&self.session.deck.config)));
        }
        self.gather_button(ui);
        ui.separator();
        self.export_buttons(ui, false);
        if self.updates.is_some() {
            ui.separator();
            self.update_menu_items(ui);
        }
    }

    fn gather_button(&mut self, ui: &mut egui::Ui) {
        let elsewhere = self.session.pictures_elsewhere().len();
        if theme::menu_item_enabled(ui, elsewhere > 0, icon::IMAGES, "Gather pictures")
            .on_hover_text(
                "Copy the pictures that are somewhere else into a folder next to the deck, \
                 so that the deck's folder has all it needs",
            )
            .on_disabled_hover_text("Every picture is in the deck's folder already.")
            .clicked()
        {
            self.notice = Some(match self.session.gather_pictures() {
                Ok(1) => "Copied 1 picture next to the deck.".to_owned(),
                Ok(count) => format!("Copied {count} pictures next to the deck."),
                Err(problem) => problem,
            });
        }
    }

    /// The three ways out of Suit: as menu entries, or as the tools of the Export mode.
    fn export_buttons(&mut self, ui: &mut egui::Ui, as_tools: bool) {
        let entries = [
            (
                icon::FILE_PDF,
                "Export PDF…",
                "The slides as a PDF, to print or to hand out",
            ),
            (
                icon::GLOBE,
                "Export website…",
                "The slides as a website, to watch in any browser, on any device, and to \
                 put online",
            ),
            (
                icon::FILE_PY,
                "Export Python",
                "The deck as Manim code for manim-slides, next to the deck",
            ),
        ];
        for (index, (glyph, label, hover)) in entries.into_iter().enumerate() {
            let enabled = index != 1 || self.website.is_none();
            let response = match as_tools {
                true => theme::tool_enabled(ui, enabled, glyph, label, hover),
                false => theme::menu_item_enabled(ui, enabled, glyph, label).on_hover_text(hover),
            };
            let response =
                response.on_disabled_hover_text("A website is being made; see the bar below.");
            if !as_tools {
                theme::name(&response, enabled, label);
            }
            if response.clicked() {
                match index {
                    0 => self.dialog = Some(Dialog::Pdf(PdfForm::default())),
                    1 => self.dialog = Some(Dialog::Website(self.website_choices())),
                    _ => {
                        self.notice = Some(match self.session.export() {
                            Ok(path) => format!("Exported to {}", path.display()),
                            Err(problem) => problem,
                        });
                    }
                }
                ui.close();
            }
        }
    }

    fn export_tools(&mut self, ui: &mut egui::Ui) {
        self.export_buttons(ui, true);
        ui.separator();
        let elsewhere = self.session.pictures_elsewhere().len();
        if theme::tool_enabled(
            ui,
            elsewhere > 0,
            icon::IMAGES,
            "Gather the pictures",
            "Copy the pictures that are somewhere else into a folder next to the deck",
        )
        .on_disabled_hover_text("Every picture is in the deck's folder already.")
        .clicked()
        {
            self.notice = Some(match self.session.gather_pictures() {
                Ok(1) => "Copied 1 picture next to the deck.".to_owned(),
                Ok(count) => format!("Copied {count} pictures next to the deck."),
                Err(problem) => problem,
            });
        }
    }

    /// How a presentation runs, as the tools of the Slideshow mode.
    fn slideshow_tools(&mut self, ui: &mut egui::Ui) {
        if theme::tool(
            ui,
            icon::SKIP_BACK,
            "From the start",
            "Present from the first slide",
        )
        .clicked()
        {
            self.session.select(0, None);
            self.start_presenting(ui.ctx());
        }
        ui.separator();
        let options = &mut self.present_options;
        ui.checkbox(
            &mut options.start_paused,
            "Wait for a key before the first slide",
        );
        ui.checkbox(
            &mut options.next_ends_loops,
            "Let a looping slide finish its round before moving on",
        );
        ui.checkbox(&mut options.leave_after_last, "Leave after the last slide");
        ui.checkbox(
            &mut options.run_through,
            "Run through without waiting for keys",
        );
        ui.separator();
        ui.checkbox(
            &mut self.notes_shown,
            "Show my notes in a second window (N)",
        );
        let mut ahead = self.session.records_ahead_of_time();
        let asked = ui
            .checkbox(&mut ahead, "Get the slides ready to play while I edit")
            .on_hover_text(
                "Manim plays every slide through in the background whenever the deck rests, \
                 so that Play and Present start at once. Off, a slide is played through \
                 when it is first asked for.",
            );
        if asked.changed() {
            self.session.record_ahead_of_time(ahead);
        }
    }

    /// The bar along the bottom: what Manim is doing, what was done last, the problems,
    /// and the deck's size.
    pub(crate) fn status_bar(&mut self, ui: &mut egui::Ui) {
        let p = theme::of(ui);
        ui.horizontal(|ui| {
            ui.set_height(28.0);
            ui.add_space(4.0);
            let config = &self.session.deck.config;
            let frames: u32 = self
                .session
                .checked
                .slides
                .iter()
                .map(|s| s.frames + s.gap_frames)
                .sum();
            let slides = match self.session.deck.slides.len() {
                1 => "1 slide".to_owned(),
                count => format!("{count} slides"),
            };
            ui.label(
                RichText::new(format!(
                    "{slides} · {} · {}×{} at {} fps",
                    style::seconds(f64::from(frames) / f64::from(config.fps)),
                    config.width,
                    config.height,
                    config.fps
                ))
                .color(p.weak),
            );
            ui.add_space(8.0);
            self.website_progress(ui);
            self.preview_status(ui);
            if let Some(notice) = &self.notice {
                // A long one is cut short rather than run into what is on the right; all of
                // it shows when the pointer rests on it.
                let room = (ui.available_width() - 180.0).max(120.0);
                ui.scope(|ui| {
                    ui.set_max_width(room);
                    let label = egui::Label::new(RichText::new(notice).color(p.weak)).truncate();
                    ui.add(label).on_hover_text(notice);
                });
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(6.0);
                self.problems_badge(ui);
            });
        });
    }

    /// What the preview is doing, when it is doing something or could not.
    fn preview_status(&mut self, ui: &mut egui::Ui) {
        let p = theme::of(ui);
        let now = ui.input(|input| input.time);
        let running = self.session.preview == Preview::Running;
        let since = *self.asking_since.get_or_insert(now);
        if !running {
            self.asking_since = None;
        }
        match &self.session.preview {
            Preview::Running => {
                ui.spinner();
                // The slide on the canvas is done first; the ones after it may have moved
                // with it, and are done next.
                ui.label(
                    RichText::new(match self.session.catching_up_after() {
                        true => "Updating the slides after this one…",
                        false => "Asking Manim…",
                    })
                    .color(p.weak),
                );
                // What takes this long may never finish; nobody should have to wait it
                // out or close the window.
                if now - since > PATIENCE {
                    if ui
                        .small_button("Stop")
                        .on_hover_text("Stop Manim. The canvas keeps what it last showed.")
                        .clicked()
                    {
                        self.session.stop_preview();
                    }
                } else {
                    ui.ctx()
                        .request_repaint_after(std::time::Duration::from_millis(500));
                }
            }
            Preview::Failed(reason) => {
                // The bar has room for a sentence. All of it is under Problems, and on
                // hover.
                let short: String = reason.chars().take(90).collect();
                let more = if reason.chars().count() > 90 {
                    "…"
                } else {
                    ""
                };
                ui.label(theme::glyph(icon::WARNING).color(p.warning));
                ui.colored_label(p.warning, format!("Preview stopped: {short}{more}"))
                    .on_hover_text(reason.as_str());
                if ui.small_button("Try again").clicked() {
                    self.session.refresh_preview();
                }
            }
            Preview::Stopped => {
                ui.colored_label(p.warning, "Preview stopped.");
                if ui.small_button("Try again").clicked() {
                    self.session.refresh_preview();
                }
            }
            Preview::Ready => {}
        }
    }

    /// How many problems there are, as a button that shows or hides the list of them.
    fn problems_badge(&mut self, ui: &mut egui::Ui) {
        let p = theme::of(ui);
        let count = self.problem_count();
        let (glyph, words, color) = match count {
            0 => (icon::CHECK_CIRCLE, "Ready to export".to_owned(), p.success),
            1 => (icon::WARNING_CIRCLE, "1 problem".to_owned(), p.warning),
            n => (icon::WARNING_CIRCLE, format!("{n} problems"), p.warning),
        };
        let shown = self.problems_shown();
        let text = (
            theme::glyph(glyph).color(color),
            RichText::new(&words).color(color),
        );
        let button = ui
            .add(egui::Button::new(text).frame(false).selected(shown))
            .on_hover_text(match shown {
                true => "Hide the list of problems",
                false => "Show the list of problems",
            });
        theme::name(&button, true, &words);
        if button.clicked() {
            self.problems_open = Some(!shown);
        }
    }

    /// Saves to the deck's file, asking for one if it has none.
    pub(crate) fn save(&mut self) {
        if self.session.path.is_none() {
            self.ask_where_to_save(None);
            return;
        }
        self.notice = Some(match self.session.save() {
            Ok(()) => "Saved.".to_owned(),
            Err(problem) => problem,
        });
        self.note_recent();
    }

    pub(crate) fn ask_where_to_save(&mut self, then: Option<AfterDiscard>) {
        let browser = Browser::new(Purpose::SaveDeck, &self.suggested_path());
        self.dialog = Some(Dialog::SaveAs { browser, then });
    }

    /// The deck's file, or a name for it in the folder the editor was started in.
    fn suggested_path(&self) -> PathBuf {
        self.session.path.clone().unwrap_or_else(|| {
            std::env::current_dir()
                .unwrap_or_default()
                .join("untitled.suit.json")
        })
    }

    /// The folder to start looking for files in: the deck's own.
    pub(crate) fn deck_folder(&self) -> PathBuf {
        let path = self.suggested_path();
        path.parent().map(PathBuf::from).unwrap_or(path)
    }

    /// Does `then`, first asking about unsaved changes if there are any.
    pub(crate) fn leave(&mut self, then: AfterDiscard, ctx: &egui::Context) {
        match self.session.is_dirty() {
            true => self.dialog = Some(Dialog::Discard { then }),
            false => self.proceed(then, ctx),
        }
    }

    fn proceed(&mut self, then: AfterDiscard, ctx: &egui::Context) {
        self.dialog = None;
        match then {
            AfterDiscard::New => self.open(Session::blank(), ctx),
            AfterDiscard::Sample => self.open(Session::sample(), ctx),
            AfterDiscard::Template(index) => {
                if let Some(item) = self.library.items.get(index) {
                    let session = Session::from_template(&item.deck);
                    self.notice = Some(format!("A new deck from {}.", item.name));
                    self.open(session, ctx);
                }
            }
            AfterDiscard::Open => {
                let browser = Browser::new(Purpose::OpenDeck, &self.deck_folder());
                self.dialog = Some(Dialog::Open(browser));
            }
            AfterDiscard::Recent(place) => {
                let lately = self.recent.as_ref().map(|recent| recent.decks());
                let Some(deck) = lately.and_then(|decks| decks.get(place).map(PathBuf::from))
                else {
                    return;
                };
                match Session::open(&deck) {
                    Ok(session) => self.open(session, ctx),
                    Err(reason) => {
                        if let Some(recent) = &mut self.recent {
                            recent.forget(&deck);
                        }
                        self.notice = Some(reason);
                    }
                }
            }
            AfterDiscard::Asked => {
                let Some(deck) = self.asked.take() else {
                    return;
                };
                match Session::open(&deck) {
                    Ok(session) => self.open(session, ctx),
                    Err(problem) => {
                        self.notice = Some(format!("Suit could not open this file: {problem}"));
                    }
                }
            }
            AfterDiscard::Quit => {
                self.leaving = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            AfterDiscard::Update => self.install_update(),
        }
    }

    /// The window is being closed: with unsaved changes, that waits for an answer.
    pub(crate) fn closing(&mut self, ctx: &egui::Context) {
        let asked = ctx.input(|input| input.viewport().close_requested());
        if asked && !self.leaving && self.session.is_dirty() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.stop_presenting(ctx);
            self.dialog = Some(Dialog::Discard {
                then: AfterDiscard::Quit,
            });
        } else if asked && let Some(keeper) = self.keeper.take() {
            // Closing as it should: saved, or its changes thrown away on purpose.
            keeper.finish();
        }
    }

    pub(crate) fn dialogs(&mut self, ctx: &egui::Context) {
        let Some(dialog) = self.dialog.take() else {
            return;
        };
        // Each arm either puts a dialog back to keep it open, or leaves `self.dialog` empty.
        match dialog {
            Dialog::Discard { then } => {
                let mut choice = None;
                egui::Window::new("Unsaved changes")
                    .collapsible(false)
                    .resizable(false)
                    .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
                    .show(ctx, |ui| {
                        ui.label("This deck has changes that are not saved.");
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            if ui.button(RichText::new("Save them").strong()).clicked() {
                                choice = Some(Unsaved::Save);
                            }
                            if ui.button("Throw them away").clicked() {
                                choice = Some(Unsaved::Discard);
                            }
                            if ui.button("Keep editing").clicked() {
                                choice = Some(Unsaved::Stay);
                            }
                        });
                    });
                match choice {
                    None => self.dialog = Some(Dialog::Discard { then }),
                    Some(Unsaved::Stay) => {}
                    Some(Unsaved::Discard) => self.proceed(then, ctx),
                    Some(Unsaved::Save) if self.session.path.is_none() => {
                        self.ask_where_to_save(Some(then));
                    }
                    Some(Unsaved::Save) => match self.session.save() {
                        Ok(()) => self.proceed(then, ctx),
                        Err(problem) => self.notice = Some(problem),
                    },
                }
            }
            Dialog::Open(mut browser) => match browser.show(ctx) {
                Answer::Pending => self.dialog = Some(Dialog::Open(browser)),
                Answer::Cancelled => {}
                Answer::Chosen(path) => match Session::open(&path) {
                    Ok(session) => self.open(session, ctx),
                    Err(reason) => self.dialog = Some(Dialog::Open(browser.with_problem(reason))),
                },
            },
            Dialog::SaveAs { mut browser, then } => match browser.show(ctx) {
                Answer::Pending => self.dialog = Some(Dialog::SaveAs { browser, then }),
                Answer::Cancelled => {}
                Answer::Chosen(path) => match self.session.save_as(&path) {
                    Ok(()) => {
                        self.notice = Some("Saved.".to_owned());
                        self.note_recent();
                        if let Some(then) = then {
                            self.proceed(then, ctx);
                        }
                    }
                    Err(reason) => {
                        let browser = browser.with_problem(reason);
                        self.dialog = Some(Dialog::SaveAs { browser, then });
                    }
                },
            },
            Dialog::Pdf(mut form) => {
                if let exports::Answer::Pending = self.pdf_form(ctx, &mut form) {
                    self.dialog = Some(Dialog::Pdf(form));
                }
            }
            Dialog::Website(mut form) => {
                if let exports::Answer::Pending = self.website_form(ctx, &mut form) {
                    self.dialog = Some(Dialog::Website(form));
                }
            }
            Dialog::Deck(mut form) => {
                if let exports::Answer::Pending = self.deck_form(ctx, &mut form) {
                    self.dialog = Some(Dialog::Deck(form));
                }
            }
            Dialog::Picture(mut browser) => match browser.show(ctx) {
                Answer::Pending => self.dialog = Some(Dialog::Picture(browser)),
                Answer::Cancelled => {}
                Answer::Chosen(path) => self.picked = self.session.add_picture(&path),
            },
        }
    }
}

/// What to do about unsaved changes.
enum Unsaved {
    Save,
    Discard,
    Stay,
}
