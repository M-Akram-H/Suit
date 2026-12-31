//! Orders given to the window from outside what it draws: on a Mac, the menus along the
//! top of the screen. Each does what its button or menu entry in the window does, so there
//! is one way of doing everything.

use std::path::PathBuf;

use eframe::egui;

use crate::{
    SuitApp,
    bar::{AfterDiscard, Dialog, Mode},
    exports::PdfForm,
    library::LibraryView,
    settings::DeckForm,
    theme::Choice,
};

/// Something the window is asked to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Order {
    New,
    NewFromTemplate,
    Open,
    /// One of the decks opened lately.
    OpenRecent(PathBuf),
    OpenSample,
    Save,
    SaveAs,
    Library,
    DeckSettings,
    GatherPictures,
    ExportPdf,
    ExportWebsite,
    ExportPython,
    DeleteStep,
    /// The command search.
    Find,
    Show(Mode),
    Theme(Choice),
    ToggleProblems,
    Present,
    PresentFromStart,
    ToggleNotes,
    CheckForUpdates,
    /// Close the window, asking about unsaved changes first.
    Quit,
}

/// How things stand, for whoever offers the orders: what is to be greyed out or ticked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Standing {
    /// Presenting: the window is the slides, and takes no orders but to quit.
    pub presenting: bool,
    /// A question or a search is open, and is to be answered first.
    pub asking: bool,
    pub step_selected: bool,
    pub website_being_made: bool,
    pub updates_offered: bool,
    pub mode: Mode,
    pub theme: Choice,
    pub problems_shown: bool,
    pub notes_shown: bool,
    /// The decks opened lately that are still there, newest first; `None` where they are
    /// not remembered.
    pub recent: Option<Vec<PathBuf>>,
}

impl SuitApp {
    pub fn standing(&self) -> Standing {
        Standing {
            presenting: self.presenting.is_some(),
            asking: self.asking(),
            step_selected: self.session.step.is_some(),
            website_being_made: self.website.is_some(),
            updates_offered: self.updates.is_some(),
            mode: self.mode,
            theme: self.theme,
            problems_shown: self.problems_shown(),
            notes_shown: self.notes_shown,
            recent: self
                .recent
                .as_ref()
                .map(|recent| recent.decks().into_iter().map(PathBuf::from).collect()),
        }
    }

    fn asking(&self) -> bool {
        self.dialog.is_some()
            || self.grouping.is_some()
            || self.palette.is_some()
            || self.library_view.is_some()
            || !self.left_behind.is_empty()
    }

    /// Does what `order` asks. While presenting, or with a question open, only what
    /// cannot get in the way of it is done.
    pub fn obey(&mut self, order: Order, ctx: &egui::Context) {
        match order {
            Order::Quit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            _ if self.presenting.is_some() => {}
            Order::Theme(choice) => self.set_theme(choice, ctx),
            _ if self.asking() => {}
            Order::New => self.leave(AfterDiscard::New, ctx),
            Order::NewFromTemplate => self.open_library(LibraryView::decks()),
            Order::Open => self.leave(AfterDiscard::Open, ctx),
            Order::OpenRecent(deck) => {
                let lately = self.recent.iter().flat_map(|recent| recent.decks());
                if let Some(place) = lately.into_iter().position(|known| known == deck) {
                    self.leave(AfterDiscard::Recent(place), ctx);
                }
            }
            Order::OpenSample => self.leave(AfterDiscard::Sample, ctx),
            Order::Save => self.save(),
            Order::SaveAs => self.ask_where_to_save(None),
            Order::Library => self.open_library(LibraryView::default()),
            Order::DeckSettings => {
                self.dialog = Some(Dialog::Deck(DeckForm::of(&self.session.deck.config)));
            }
            Order::GatherPictures => self.gather_pictures(),
            Order::ExportPdf => self.dialog = Some(Dialog::Pdf(PdfForm::default())),
            Order::ExportWebsite if self.website.is_some() => {}
            Order::ExportWebsite => {
                self.dialog = Some(Dialog::Website(self.website_choices()));
            }
            Order::ExportPython => self.export_python(),
            Order::DeleteStep => self.session.delete_step(),
            Order::Find => self.open_palette(),
            Order::Show(mode) => self.mode = mode,
            Order::ToggleProblems => self.problems_open = Some(!self.problems_shown()),
            Order::Present => self.start_presenting(ctx),
            Order::PresentFromStart => {
                self.session.select(0, None);
                self.start_presenting(ctx);
            }
            Order::ToggleNotes => self.notes_shown = !self.notes_shown,
            Order::CheckForUpdates => self.check_for_updates(ctx, true),
        }
        ctx.request_repaint();
    }

    pub(crate) fn gather_pictures(&mut self) {
        self.notice = Some(match self.session.gather_pictures() {
            Ok(0) => "Every picture is in the deck's folder already.".to_owned(),
            Ok(1) => "Copied 1 picture next to the deck.".to_owned(),
            Ok(count) => format!("Copied {count} pictures next to the deck."),
            Err(problem) => problem,
        });
    }

    pub(crate) fn export_python(&mut self) {
        self.notice = Some(match self.session.export() {
            Ok(path) => format!("Exported to {}", path.display()),
            Err(problem) => problem,
        });
    }
}
