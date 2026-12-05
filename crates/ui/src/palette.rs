//! The command search (Ctrl+K): a few letters find anything Suit can do, and Enter does it.

use eframe::egui::{self, Align2, Key, RichText, vec2};

use suit_engine::library::Library;

use crate::{
    SuitApp,
    bar::{AfterDiscard, Dialog, Mode},
    exports::{PdfForm, WebsiteForm},
    library::LibraryView,
    settings::DeckForm,
    stage::{MORE, PALETTE},
    theme::{self, icon},
};

/// What a command does.
#[derive(Clone, Debug, PartialEq)]
enum Act {
    Add(&'static str, &'static str),
    Picture,
    NamedValue,
    AddSlide,
    DuplicateSlide,
    DeleteSlide,
    ClearSlide,
    MatrixSlide,
    CopyStep,
    PasteStep,
    DeleteStep,
    Present,
    PresentFromStart,
    Save,
    SaveAs,
    Open,
    New,
    Sample,
    DeckSettings,
    Pdf,
    Website,
    Python,
    Undo,
    Redo,
    Theme(theme::Choice),
    Mode(Mode),
    Library,
    Templates,
    /// Put the piece at this place in the library on the slide.
    Piece(usize),
    /// Start a deck from the template at this place in the library.
    Template(usize),
}

/// One thing the search can find.
struct Entry {
    glyph: &'static str,
    label: String,
    /// Other words it is found by.
    also: String,
    act: Act,
}

/// The search while it is open: what has been typed, and which match is chosen.
#[derive(Default)]
pub struct Palette {
    typed: String,
    chosen: usize,
    /// Whether the keyboard has been given to the field yet.
    focused: bool,
}

fn entries(library: &Library) -> Vec<Entry> {
    let entry = |glyph, label: &str, also: &str, act| Entry {
        glyph,
        label: label.to_owned(),
        also: also.to_owned(),
        act,
    };
    let mut all = Vec::new();
    for (label, ctor, glyph) in PALETTE {
        all.push(entry(
            glyph,
            &format!("Add {}", label.to_lowercase()),
            "new object put",
            Act::Add(label, ctor),
        ));
    }
    for (label, ctor) in MORE {
        let label = label.trim_end_matches('…');
        all.push(entry(
            icon::PLUS_CIRCLE,
            &format!("Add {}", label.to_lowercase()),
            "new object put",
            Act::Add(label, ctor),
        ));
    }
    let fixed = [
        (
            icon::IMAGE,
            "Add picture",
            "image photo file new object",
            Act::Picture,
        ),
        (
            icon::HASH,
            "Add named value",
            "number variable constant",
            Act::NamedValue,
        ),
        (icon::PLUS_SQUARE, "Add slide", "new slide", Act::AddSlide),
        (
            icon::COPY,
            "Duplicate this slide",
            "copy slide",
            Act::DuplicateSlide,
        ),
        (
            icon::TRASH,
            "Delete this slide",
            "remove slide",
            Act::DeleteSlide,
        ),
        (
            icon::BROOM,
            "Clear the slide",
            "fade out everything empty",
            Act::ClearSlide,
        ),
        (
            icon::GRID_FOUR,
            "Apply a matrix to the slide",
            "linear transformation map shear rotate stretch reflect everything",
            Act::MatrixSlide,
        ),
        (icon::COPY_SIMPLE, "Copy step", "clipboard", Act::CopyStep),
        (
            icon::CLIPBOARD_TEXT,
            "Paste step",
            "clipboard",
            Act::PasteStep,
        ),
        (icon::TRASH, "Delete step", "remove step", Act::DeleteStep),
        (
            icon::PLAY,
            "Present",
            "slideshow full screen show",
            Act::Present,
        ),
        (
            icon::SKIP_BACK,
            "Present from the start",
            "slideshow first slide",
            Act::PresentFromStart,
        ),
        (icon::FLOPPY_DISK, "Save", "file", Act::Save),
        (
            icon::FLOPPY_DISK_BACK,
            "Save as…",
            "file rename",
            Act::SaveAs,
        ),
        (icon::FOLDER_OPEN, "Open…", "file deck", Act::Open),
        (icon::FILE_PLUS, "New deck", "file empty", Act::New),
        (
            icon::SPARKLE,
            "Open the sample deck",
            "example",
            Act::Sample,
        ),
        (
            icon::SLIDERS_HORIZONTAL,
            "Deck settings…",
            "size resolution frame rate fps background hold",
            Act::DeckSettings,
        ),
        (icon::FILE_PDF, "Export PDF…", "print hand out", Act::Pdf),
        (
            icon::GLOBE,
            "Export website…",
            "web online video html",
            Act::Website,
        ),
        (
            icon::FILE_PY,
            "Export Python",
            "manim code manim-slides",
            Act::Python,
        ),
        (icon::ARROW_U_UP_LEFT, "Undo", "back", Act::Undo),
        (icon::ARROW_U_UP_RIGHT, "Redo", "again", Act::Redo),
        (
            icon::SUN,
            "Light theme",
            "look colours bright",
            Act::Theme(theme::Choice::Light),
        ),
        (
            icon::MOON,
            "Dark theme",
            "look colours night",
            Act::Theme(theme::Choice::Dark),
        ),
        (
            icon::CIRCLE_HALF,
            "Theme as the system is",
            "look colours automatic",
            Act::Theme(theme::Choice::System),
        ),
        (
            icon::SHAPES,
            "Build",
            "mode objects tools",
            Act::Mode(Mode::Build),
        ),
        (
            icon::PROJECTOR_SCREEN,
            "Slideshow settings",
            "mode present options",
            Act::Mode(Mode::Slideshow),
        ),
        (
            icon::EXPORT,
            "Export",
            "mode pdf website python",
            Act::Mode(Mode::Export),
        ),
    ];
    for (glyph, label, also, act) in fixed {
        all.push(entry(glyph, label, also, act));
    }
    all.push(entry(
        icon::BOOKS,
        "Library",
        "templates pieces examples snippets mine own",
        Act::Library,
    ));
    all.push(entry(
        icon::CARDS,
        "New from a template…",
        "deck start library",
        Act::Templates,
    ));
    for (index, item) in library.items.iter().enumerate() {
        let also = format!("library {} {}", item.family, item.about).to_lowercase();
        all.push(match item.is_template() {
            true => entry(
                icon::CARDS,
                &format!("New deck from {}", item.name),
                &format!("template {also}"),
                Act::Template(index),
            ),
            false => entry(
                icon::PUZZLE_PIECE,
                &format!("Put on the slide: {}", item.name),
                &format!("piece add {also}"),
                Act::Piece(index),
            ),
        });
    }
    all
}

/// The entries whose words hold every word typed, the best first: those whose name starts
/// with what was typed, then those whose name has it, then the rest.
fn matching<'e>(all: &'e [Entry], typed: &str) -> Vec<&'e Entry> {
    let typed = typed.trim().to_lowercase();
    let words: Vec<&str> = typed.split_whitespace().collect();
    let mut found: Vec<(u8, &Entry)> = all
        .iter()
        .filter_map(|entry| {
            let name = entry.label.to_lowercase();
            let everything = format!("{name} {}", entry.also);
            if !words.iter().all(|word| everything.contains(word)) {
                return None;
            }
            let rank = match () {
                _ if typed.is_empty() => 1,
                _ if name.starts_with(&typed) || name.contains(&format!(" {typed}")) => 0,
                _ if name.contains(&typed) => 1,
                _ => 2,
            };
            Some((rank, entry))
        })
        .collect();
    found.sort_by_key(|(rank, _)| *rank);
    found.into_iter().map(|(_, entry)| entry).collect()
}

/// How many matches are shown at once.
const SHOWN: usize = 9;

impl SuitApp {
    pub(crate) fn open_palette(&mut self) {
        self.palette = Some(Palette::default());
    }

    /// The search, while it is open.
    pub(crate) fn palette(&mut self, ctx: &egui::Context) {
        let Some(palette) = &mut self.palette else {
            return;
        };
        let all = entries(&self.library);
        let found = matching(&all, &palette.typed);
        let (escape, up, down, enter) = ctx.input_mut(|input| {
            (
                input.consume_key(egui::Modifiers::NONE, Key::Escape),
                input.consume_key(egui::Modifiers::NONE, Key::ArrowUp),
                input.consume_key(egui::Modifiers::NONE, Key::ArrowDown),
                input.consume_key(egui::Modifiers::NONE, Key::Enter),
            )
        });
        let last = found.len().min(SHOWN).saturating_sub(1);
        if up {
            palette.chosen = palette.chosen.saturating_sub(1);
        }
        if down {
            palette.chosen = (palette.chosen + 1).min(last);
        }
        palette.chosen = palette.chosen.min(last);
        let mut act = None;
        let mut close = escape;
        let p = theme::palette(ctx.global_style().visuals.dark_mode);
        egui::Window::new("Find tools and commands")
            .title_bar(false)
            .resizable(false)
            .collapsible(false)
            .anchor(Align2::CENTER_TOP, vec2(0.0, 84.0))
            .fixed_size(vec2(520.0, 0.0))
            .show(ctx, |ui| {
                let field = egui::TextEdit::singleline(&mut palette.typed)
                    .hint_text("Type a tool, an object or a command")
                    .desired_width(f32::INFINITY)
                    .font(egui::FontId::proportional(15.0))
                    .margin(vec2(10.0, 8.0));
                let typed = ui.add(field);
                typed.widget_info(|| {
                    egui::WidgetInfo::labeled(
                        egui::WidgetType::TextEdit,
                        true,
                        "Find tools and commands",
                    )
                });
                if !palette.focused {
                    typed.request_focus();
                    palette.focused = true;
                }
                if typed.changed() {
                    palette.chosen = 0;
                }
                ui.add_space(4.0);
                if found.is_empty() {
                    ui.label(RichText::new("Nothing is called that.").color(p.weak));
                }
                for (index, entry) in found.iter().take(SHOWN).enumerate() {
                    let chosen = index == palette.chosen;
                    let color = match chosen {
                        true => p.accent_text,
                        false => p.text,
                    };
                    let text = (
                        theme::glyph(entry.glyph).color(color),
                        RichText::new(&entry.label).color(color),
                    );
                    let row = egui::Button::new(text)
                        .frame(chosen)
                        // A fill shows even on a button without a frame: only the chosen one has it.
                        .fill(match chosen {
                            true => p.accent_bg,
                            false => egui::Color32::TRANSPARENT,
                        })
                        .stroke(egui::Stroke::NONE)
                        .min_size(vec2(ui.available_width(), 30.0));
                    let row = ui.add(row);
                    theme::name(&row, true, &entry.label);
                    // A pointer that only happens to rest there does not take the choice
                    // from the keys: one that moves onto a row does.
                    if row.hovered() && ui.input(|input| input.pointer.is_moving()) {
                        palette.chosen = index;
                    }
                    if row.clicked() {
                        act = Some(entry.act.clone());
                    }
                }
                ui.add_space(2.0);
                ui.label(
                    RichText::new("↑ ↓ to choose · Enter to do it · Esc to close")
                        .size(11.5)
                        .color(p.weak),
                );
            });
        if enter && let Some(entry) = found.get(palette.chosen) {
            act = Some(entry.act.clone());
        }
        if act.is_some() || close {
            close = true;
        }
        if close {
            self.palette = None;
        }
        if let Some(act) = act {
            self.act(act, ctx);
        }
    }

    fn act(&mut self, act: Act, ctx: &egui::Context) {
        match act {
            Act::Add(label, ctor) => self.add_named(ctx, label, ctor),
            Act::Picture => self.choose_picture(),
            Act::NamedValue => {
                self.session.add_value();
            }
            Act::AddSlide => self.session.add_slide(),
            Act::DuplicateSlide => self.session.duplicate_slide(),
            Act::DeleteSlide => self.session.delete_slide(),
            Act::ClearSlide => {
                if self.session.clear_slide().is_none() {
                    self.notice = Some("Nothing is on the slide here.".to_owned());
                }
            }
            Act::MatrixSlide => {
                if self.session.transform_slide(crate::steps::SHEAR).is_none() {
                    self.notice = Some("Nothing is on the slide here.".to_owned());
                }
            }
            Act::CopyStep => self.copy_step(ctx),
            Act::PasteStep => self.paste_step(),
            Act::DeleteStep => self.session.delete_step(),
            Act::Present => self.start_presenting(ctx),
            Act::PresentFromStart => {
                self.session.select(0, None);
                self.start_presenting(ctx);
            }
            Act::Save => self.save(),
            Act::SaveAs => self.ask_where_to_save(None),
            Act::Open => self.leave(AfterDiscard::Open, ctx),
            Act::New => self.leave(AfterDiscard::New, ctx),
            Act::Sample => self.leave(AfterDiscard::Sample, ctx),
            Act::DeckSettings => {
                self.dialog = Some(Dialog::Deck(DeckForm::of(&self.session.deck.config)));
            }
            Act::Pdf => self.dialog = Some(Dialog::Pdf(PdfForm::default())),
            Act::Website if self.website.is_none() => {
                self.dialog = Some(Dialog::Website(WebsiteForm::default()));
            }
            Act::Website => self.notice = Some("A website is being made already.".to_owned()),
            Act::Python => {
                self.notice = Some(match self.session.export() {
                    Ok(path) => format!("Exported to {}", path.display()),
                    Err(problem) => problem,
                });
            }
            Act::Undo => self.session.undo(),
            Act::Redo => self.session.redo(),
            Act::Theme(choice) => self.set_theme(choice, ctx),
            Act::Mode(mode) => self.mode = mode,
            Act::Library => self.open_library(LibraryView::default()),
            Act::Templates => self.open_library(LibraryView::decks()),
            Act::Piece(index) => self.put_piece(index, false),
            Act::Template(index) => self.leave(AfterDiscard::Template(index), ctx),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_typed_finds_what_is_meant_first() {
        let all = entries(&Library::builtin());
        let names = |typed: &str| -> Vec<String> {
            matching(&all, typed)
                .into_iter()
                .take(3)
                .map(|entry| entry.label.clone())
                .collect()
        };
        assert_eq!(names("circ")[0], "Add circle");
        assert_eq!(names("pdf")[0], "Export PDF…");
        assert_eq!(names("dark")[0], "Dark theme");
        assert_eq!(names("matrix")[0], "Add matrix");
        assert!(
            names("fps").contains(&"Deck settings…".to_owned()),
            "found by its other words"
        );
        assert!(names("zzz").is_empty());
        assert_eq!(
            names("binary tree")[0],
            "Put on the slide: Searching a binary tree"
        );
        assert_eq!(names("lecture")[0], "New deck from Lecture");
        assert_eq!(
            matching(&all, "").len(),
            all.len(),
            "nothing typed: everything"
        );
    }
}
