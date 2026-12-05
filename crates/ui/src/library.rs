//! The library: pieces to put on a slide, decks to start from, and the person's own.

use std::collections::HashMap;

use eframe::egui::{self, RichText, vec2};
use suit_engine::library::{Item, MINE};

use crate::{
    SuitApp,
    bar::AfterDiscard,
    canvas::{Frame, rasterize},
    theme::{self, icon},
};

/// Which of them are shown.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Show {
    #[default]
    All,
    Pieces,
    Decks,
}

/// The library while it is open.
#[derive(Default)]
pub struct LibraryView {
    /// The family looked at; `None` for all of them.
    family: Option<String>,
    typed: String,
    show: Show,
    /// Keeping something in the library, while that is being done.
    keep: Option<KeepForm>,
}

impl LibraryView {
    /// The library showing only decks to start from.
    pub fn decks() -> LibraryView {
        LibraryView {
            show: Show::Decks,
            ..LibraryView::default()
        }
    }

    /// The library showing only what `typed` is about. For the tests, and for finding.
    pub fn finding(typed: &str) -> LibraryView {
        LibraryView {
            typed: typed.to_owned(),
            ..LibraryView::default()
        }
    }
}

/// What is asked before something is kept in the library.
pub struct KeepForm {
    name: String,
    family: String,
    /// The whole deck, as a template; else the selected slide, as a piece.
    whole_deck: bool,
    /// Whether what has that name already may be replaced.
    replace: bool,
    problem: Option<String>,
}

/// What was asked for, done once the window has been drawn.
enum Wanted {
    Piece(usize),
    OnNewSlides(usize),
    NewDeck(usize),
    Keep(bool),
    OpenFolder,
}

/// The pictures of the library, made into textures once.
#[derive(Default)]
pub struct Pictures {
    made: HashMap<String, Option<egui::TextureHandle>>,
}

impl Pictures {
    fn of(&mut self, ctx: &egui::Context, item: &Item) -> Option<egui::TextureHandle> {
        let bytes = item.picture.as_ref()?;
        let key = match &item.file {
            Some(file) => format!("{}#{}", file.display(), bytes.len()),
            None => format!("{}/{}", item.family, item.name),
        };
        self.made
            .entry(key.clone())
            .or_insert_with(|| {
                let pixmap = tiny_skia::Pixmap::decode_png(bytes).ok()?;
                let size = [pixmap.width() as usize, pixmap.height() as usize];
                let image = egui::ColorImage::from_rgba_premultiplied(size, pixmap.data());
                Some(ctx.load_texture(key, image, egui::TextureOptions::LINEAR))
            })
            .clone()
    }
}

/// The width of a card.
const CARD: f32 = 256.0;

impl SuitApp {
    /// Opens the library, as `view` says.
    pub(crate) fn open_library(&mut self, view: LibraryView) {
        self.library.refresh();
        self.library_view = Some(view);
    }

    /// The library, while it is open.
    pub(crate) fn library(&mut self, ctx: &egui::Context) {
        let Some(mut view) = self.library_view.take() else {
            return;
        };
        let mut open = true;
        let mut wanted = None;
        let p = theme::palette(ctx.global_style().visuals.dark_mode);
        let shown: Vec<usize> = self
            .library
            .items
            .iter()
            .enumerate()
            .filter(|(_, item)| {
                view.family
                    .as_deref()
                    .is_none_or(|family| item.family == family)
                    && match view.show {
                        Show::All => true,
                        Show::Pieces => !item.is_template(),
                        Show::Decks => item.is_template(),
                    }
                    && item.matches(&view.typed)
            })
            .map(|(index, _)| index)
            .collect();
        // As large as there is room for, up to what four cards across need: a window that
        // took the room its cards could fill would grow without end.
        let room = ctx.content_rect().size();
        let size = vec2(
            (room.x - 80.0).clamp(480.0, 1330.0),
            (room.y - 140.0).clamp(320.0, 700.0),
        );
        egui::Window::new("Library")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            // The area's own size too: it measures the window on its first frame.
            .default_size(size)
            .fixed_size(size)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 10.0])
            .show(ctx, |ui| {
                // The window's size is its whole footprint: what is inside has its margins less.
                let width = size.x - ui.spacing().window_margin.sum().x;
                ui.set_max_width(width);
                ui.horizontal(|ui| {
                    let field = egui::TextEdit::singleline(&mut view.typed)
                        .hint_text("Search the library")
                        .desired_width(260.0);
                    let field = ui.add(field);
                    field.widget_info(|| {
                        egui::WidgetInfo::labeled(
                            egui::WidgetType::TextEdit,
                            true,
                            "Search the library",
                        )
                    });
                    ui.add_space(12.0);
                    for (show, label) in [
                        (Show::All, "All"),
                        (Show::Pieces, "For a slide"),
                        (Show::Decks, "Whole decks"),
                    ] {
                        if theme::tab(ui, label, view.show == show).clicked() {
                            view.show = show;
                        }
                    }
                });
                ui.separator();
                ui.horizontal_top(|ui| {
                    ui.vertical(|ui| {
                        ui.set_width(190.0);
                        self.families(ui, &mut view);
                        ui.add_space(14.0);
                        ui.separator();
                        ui.label(RichText::new("Your own").color(p.weak).size(12.0));
                        if theme::tool(
                            ui,
                            icon::BOOKMARK_SIMPLE,
                            "Keep this slide…",
                            "Keep the selected slide in the library, to put on other slides",
                        )
                        .clicked()
                        {
                            wanted = Some(Wanted::Keep(false));
                        }
                        if theme::tool(
                            ui,
                            icon::CARDS,
                            "Keep this deck…",
                            "Keep the whole deck in the library, to start other decks from",
                        )
                        .clicked()
                        {
                            wanted = Some(Wanted::Keep(true));
                        }
                        if self.library.folder.is_some()
                            && theme::tool(
                                ui,
                                icon::FOLDER_OPEN,
                                "Open the folder",
                                "The folder the library keeps your own in. Deck files put \
                                 there are in the library; a folder in it is a family.",
                            )
                            .clicked()
                        {
                            wanted = Some(Wanted::OpenFolder);
                        }
                        for problem in &self.library.problems {
                            ui.add(
                                egui::Label::new(
                                    RichText::new(problem).size(11.5).color(p.warning),
                                )
                                .wrap(),
                            );
                        }
                    });
                    ui.separator();
                    egui::ScrollArea::vertical()
                        .auto_shrink(false)
                        .max_width(width - 190.0 - 30.0)
                        .show(ui, |ui| {
                            // The rows go one under another: the row this is in would lay
                            // them out side by side.
                            ui.vertical(|ui| {
                                if shown.is_empty() {
                                    ui.add_space(20.0);
                                    ui.label(
                                        RichText::new("Nothing here is like that.").color(p.weak),
                                    );
                                }
                                // Counted from the window's width, which is known; what is
                                // available while the window is first measured is not.
                                let room = width - 190.0 - 40.0;
                                let across = ((room + 12.0) / (CARD + 12.0)).floor().max(1.0);
                                for row in shown.chunks(across as usize) {
                                    ui.horizontal_top(|ui| {
                                        for &index in row {
                                            if let Some(asked) = self.card(ui, index) {
                                                wanted = Some(asked);
                                            }
                                        }
                                    });
                                    ui.add_space(12.0);
                                }
                            });
                        });
                });
            });
        self.keep_form(ctx, &mut view);
        match wanted {
            Some(Wanted::Piece(index)) => {
                open = false;
                self.put_piece(index, false);
            }
            Some(Wanted::OnNewSlides(index)) => {
                open = false;
                self.put_piece(index, true);
            }
            Some(Wanted::NewDeck(index)) => {
                open = false;
                self.leave(AfterDiscard::Template(index), ctx);
            }
            Some(Wanted::Keep(whole_deck)) => {
                let name = match whole_deck {
                    true => self
                        .session
                        .title()
                        .trim_end_matches(".suit.json")
                        .to_owned(),
                    false => self
                        .session
                        .deck
                        .slides
                        .get(self.session.slide)
                        .map(|slide| slide.title.clone())
                        .unwrap_or_default(),
                };
                let family = view
                    .family
                    .clone()
                    .filter(|family| self.library.own_families().contains(family))
                    .unwrap_or_else(|| MINE.to_owned());
                view.keep = Some(KeepForm {
                    name,
                    family,
                    whole_deck,
                    replace: false,
                    problem: None,
                });
            }
            Some(Wanted::OpenFolder) => {
                if let Some(folder) = &self.library.folder {
                    let _ = std::fs::create_dir_all(folder);
                    if let Err(problem) = crate::exports::open_with_the_system(folder) {
                        self.notice = Some(problem);
                    }
                }
            }
            None => {}
        }
        if open {
            self.library_view = Some(view);
        }
    }

    /// The list of families, with everything at the top.
    fn families(&self, ui: &mut egui::Ui, view: &mut LibraryView) {
        let p = theme::of(ui);
        let mut row = |ui: &mut egui::Ui, glyph: &str, label: &str, family: Option<&str>| {
            let chosen = view.family.as_deref() == family;
            let color = match chosen {
                true => p.accent_text,
                false => p.text,
            };
            let button = egui::Button::new((
                theme::glyph(glyph).color(color),
                RichText::new(label).color(color),
            ))
            .frame(chosen)
            // A fill shows even on a button without a frame: only the chosen one has it.
            .fill(match chosen {
                true => p.accent_bg,
                false => egui::Color32::TRANSPARENT,
            })
            .stroke(egui::Stroke::NONE)
            .min_size(vec2(ui.available_width(), 28.0));
            let response = ui.add(button);
            theme::name(&response, true, label);
            if response.clicked() {
                view.family = family.map(str::to_owned);
            }
        };
        row(ui, icon::BOOKS, "Everything", None);
        for family in self.library.families() {
            let glyph = match family {
                "Programming" => icon::CODE,
                "Functions and mappings" => icon::FUNCTION,
                "Linear algebra and calculus" => icon::GRID_FOUR,
                "Geometry and statistics" => icon::CHART_BAR,
                "Lectures" => icon::PRESENTATION,
                _ => icon::FOLDER_SIMPLE,
            };
            row(ui, glyph, family, Some(family));
        }
    }

    /// One piece or template, with what can be done with it. Returns what was asked.
    fn card(&mut self, ui: &mut egui::Ui, index: usize) -> Option<Wanted> {
        let p = theme::of(ui);
        let item = &self.library.items[index];
        let picture = self.library_pictures.of(ui.ctx(), item);
        let mut wanted = None;
        theme::card(ui).show(ui, |ui| {
            ui.set_width(CARD - 20.0);
            ui.vertical(|ui| {
                let size = vec2(CARD - 20.0, (CARD - 20.0) * 9.0 / 16.0);
                match picture {
                    Some(texture) => {
                        let image = egui::Image::new((texture.id(), size)).corner_radius(6);
                        ui.add(image);
                    }
                    None => {
                        let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
                        ui.painter().rect_filled(rect, 6.0, p.backdrop);
                        let glyph = match item.is_template() {
                            true => icon::CARDS,
                            false => icon::PUZZLE_PIECE,
                        };
                        ui.painter().text(
                            rect.center(),
                            egui::Align2::CENTER_CENTER,
                            glyph,
                            egui::FontId::new(30.0, egui::FontFamily::Name(theme::ICONS.into())),
                            p.weak,
                        );
                    }
                }
                ui.add_space(4.0);
                ui.label(theme::medium(&item.name).size(14.0).color(p.text));
                let what = match (item.is_template(), item.deck.slides.len()) {
                    (true, slides) => format!("{slides} slides · {}", item.family),
                    (false, _) => format!("For a slide · {}", item.family),
                };
                ui.label(RichText::new(what).size(11.5).color(p.weak));
                if !item.about.is_empty() {
                    ui.add(
                        egui::Label::new(RichText::new(&item.about).size(12.0).color(p.text))
                            .wrap(),
                    );
                }
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    if item.is_template() {
                        if theme::primary(
                            ui,
                            icon::FILE_PLUS,
                            "Start a deck",
                            "A new deck that starts as this one is",
                        )
                        .clicked()
                        {
                            wanted = Some(Wanted::NewDeck(index));
                        }
                        if ui
                            .button("Add its slides")
                            .on_hover_text("Put its slides after the selected one")
                            .clicked()
                        {
                            wanted = Some(Wanted::OnNewSlides(index));
                        }
                    } else {
                        if theme::primary(
                            ui,
                            icon::PLUS,
                            "Put on this slide",
                            "Put its objects and animations after the selected step",
                        )
                        .clicked()
                        {
                            wanted = Some(Wanted::Piece(index));
                        }
                        if ui
                            .button("On a new slide")
                            .on_hover_text("Put it on a slide of its own, after the selected one")
                            .clicked()
                        {
                            wanted = Some(Wanted::OnNewSlides(index));
                        }
                    }
                });
            });
        });
        wanted
    }

    /// Puts the piece `index` on the selected slide after the selected step, or its
    /// slides after the selected slide.
    pub(crate) fn put_piece(&mut self, index: usize, on_new_slides: bool) {
        let Some(item) = self.library.items.get(index).cloned() else {
            return;
        };
        if on_new_slides {
            self.session.insert_slides(&item.deck, &item.name);
            self.notice = Some(format!("Added {}.", item.name));
        } else if self.session.insert_piece(&item.deck, &item.name).is_some() {
            self.notice = Some(format!(
                "Added {}: its steps are after the step that was selected.",
                item.name
            ));
        } else {
            self.notice = Some(
                "This slide shows a video: pieces go on slides that are made of steps.".to_owned(),
            );
        }
        self.picked = None;
    }

    /// The form that asks what to call what is kept, and in which family.
    fn keep_form(&mut self, ctx: &egui::Context, view: &mut LibraryView) {
        let Some(form) = &mut view.keep else {
            return;
        };
        let mut done = false;
        let mut keep = false;
        let families = self.library.own_families();
        let title = match form.whole_deck {
            true => "Keep this deck in the library",
            false => "Keep this slide in the library",
        };
        egui::Window::new(title)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.label(match form.whole_deck {
                    true => "The whole deck, to start other decks from.",
                    false => "The selected slide's objects and animations, to put on other slides.",
                });
                ui.add_space(6.0);
                egui::Grid::new("keep")
                    .num_columns(2)
                    .spacing([10.0, 8.0])
                    .show(ui, |ui| {
                        ui.label("Name");
                        let field =
                            ui.add(egui::TextEdit::singleline(&mut form.name).desired_width(260.0));
                        field.widget_info(|| {
                            egui::WidgetInfo::labeled(egui::WidgetType::TextEdit, true, "Name")
                        });
                        ui.end_row();
                        ui.label("Family");
                        ui.horizontal(|ui| {
                            let field = ui.add(
                                egui::TextEdit::singleline(&mut form.family).desired_width(200.0),
                            );
                            field.widget_info(|| {
                                egui::WidgetInfo::labeled(
                                    egui::WidgetType::TextEdit,
                                    true,
                                    "Family",
                                )
                            });
                            ui.menu_button("▾", |ui| {
                                for family in &families {
                                    if ui.button(family).clicked() {
                                        form.family = family.clone();
                                        ui.close();
                                    }
                                }
                            });
                        });
                        ui.end_row();
                    });
                ui.checkbox(&mut form.replace, "Replace what has that name already");
                if let Some(problem) = &form.problem {
                    let p = theme::of(ui);
                    ui.add(egui::Label::new(RichText::new(problem).color(p.error)).wrap());
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if theme::primary(ui, icon::BOOKMARK_SIMPLE, "Keep", "Keep it in the library")
                        .clicked()
                    {
                        keep = true;
                    }
                    if ui.button("Cancel").clicked() {
                        done = true;
                    }
                });
            });
        if keep {
            let deck = match form.whole_deck {
                true => Ok(self.session.deck.clone()),
                false => self.session.slide_alone(),
            };
            let picture = self.picture_of_slide(self.session.slide);
            let kept = deck.and_then(|deck| {
                self.library.keep(
                    &form.family,
                    &form.name,
                    &deck,
                    picture.as_deref(),
                    form.replace,
                )
            });
            match kept {
                Ok(_) => {
                    self.notice = Some(format!("Kept {} in the library.", form.name.trim()));
                    done = true;
                }
                Err(problem) => form.problem = Some(problem),
            }
        }
        if done {
            view.keep = None;
        }
    }

    /// A picture of slide `index` as it rests once it has played, as PNG; `None` if
    /// Manim has not shown it yet.
    fn picture_of_slide(&self, index: usize) -> Option<Vec<u8>> {
        let rest = self.session.snapshots.last_of(index)?;
        let frame = Frame::of(&self.session.deck.config);
        let size = [480, (480.0 / frame.aspect()).round() as u32];
        let image = rasterize(
            &rest.drawn,
            frame,
            self.session.deck.config.background,
            size,
            None,
        );
        let pixels: Vec<u8> = image
            .pixels
            .iter()
            .flat_map(|pixel| pixel.to_array())
            .collect();
        let size = tiny_skia::IntSize::from_wh(size[0], size[1])?;
        tiny_skia::Pixmap::from_vec(pixels, size)?.encode_png().ok()
    }
}
