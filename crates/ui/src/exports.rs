//! Exporting a PDF or a website: the windows that ask how, and the website being made.

use std::path::{Path, PathBuf};

use eframe::egui::{self, Align2, RichText};
use suit_engine::{Job, Pages, Preview, Session, WebsiteChoices, serve};

use crate::{SuitApp, style};

/// Vercel's free plan takes no more than this in one upload from its command line.
const VERCEL_FREE: u64 = 100_000_000;

/// A password shorter than this is worth a word: it can be found by trying.
const SHORT_PASSWORD: usize = 10;

/// How a PDF is to be made.
#[derive(Clone, Copy, Default)]
pub struct PdfForm {
    pub pages: Pages,
}

/// How a website is to be made.
#[derive(Clone)]
pub struct WebsiteForm {
    /// The height of the videos; `None` for the deck's own.
    pub height: Option<u32>,
    pub notes: bool,
    pub pdf: bool,
    pub pages: Pages,
    /// Whether a graphics card may encode the videos.
    pub graphics_card: bool,
    /// Whether it is locked with a password, and the password, typed twice.
    pub locked: bool,
    pub password: String,
    pub again: String,
}

impl Default for WebsiteForm {
    fn default() -> WebsiteForm {
        WebsiteForm {
            height: None,
            notes: false,
            pdf: true,
            pages: Pages::Slides,
            graphics_card: true,
            locked: false,
            password: String::new(),
            again: String::new(),
        }
    }
}

impl WebsiteForm {
    /// Why the website cannot be locked with the password as it is typed, if it cannot.
    fn password_problem(&self) -> Option<&'static str> {
        match self.locked {
            false => None,
            true if self.password.is_empty() => Some("Choose a password."),
            true if self.password != self.again => {
                Some("Type the same password twice: they differ.")
            }
            true => None,
        }
    }
}

/// A website made, to be looked at.
#[derive(Clone)]
pub struct Made {
    pub folder: PathBuf,
    /// Whether it is locked with a password: then it is watched from a web server of this
    /// computer's own, as a browser reads it only from a web address.
    pub locked: bool,
}

/// What the window answered.
pub enum Answer {
    Pending,
    Cancelled,
    Export,
}

/// The two ways a deck can be put on paper.
fn pages_choice(ui: &mut egui::Ui, pages: &mut Pages) {
    ui.radio_value(pages, Pages::Slides, "A page for every slide, as it ends")
        .on_hover_text("The picture each slide rests on, as manim-slides makes a PDF.");
    ui.radio_value(
        pages,
        Pages::Steps,
        "A page for every step, as the slide builds up",
    )
    .on_hover_text(
        "A page whenever a step changes the picture: a handout that shows how each \
             slide is built. Empty screens are left out.",
    );
}

/// Why the deck cannot be exported as it is, if it cannot.
fn obstacle(session: &Session, folder: &Result<PathBuf, String>) -> Option<String> {
    if let Err(problem) = folder {
        return Some(problem.clone());
    }
    if session.checked.has_errors() {
        return Some("The deck has problems; fix the red ones before exporting.".to_owned());
    }
    None
}

/// Where Manim is with the deck, for a PDF, which is drawn from what it showed.
fn pdf_obstacle(session: &Session) -> Option<String> {
    match &session.preview {
        Preview::Failed(_) => Some("Manim could not run the deck; see Problems.".to_owned()),
        _ if session.shows_every_slide() => None,
        Preview::Stopped => {
            Some("The preview was stopped. Press Try again in the bar at the bottom.".to_owned())
        }
        _ => Some("Waiting for Manim to finish the slides…".to_owned()),
    }
}

fn window(title: &str) -> egui::Window<'_> {
    egui::Window::new(title)
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
}

/// The buttons at the bottom of an export window.
fn buttons(ui: &mut egui::Ui, ready: bool) -> Answer {
    ui.add_space(8.0);
    let mut answer = Answer::Pending;
    ui.horizontal(|ui| {
        let export = egui::Button::new(RichText::new("Export").strong());
        if ui.add_enabled(ready, export).clicked() {
            answer = Answer::Export;
        }
        if ui.button("Cancel").clicked() {
            answer = Answer::Cancelled;
        }
    });
    if ui.input(|input| input.key_pressed(egui::Key::Escape)) {
        answer = Answer::Cancelled;
    }
    answer
}

/// A size of the videos, written the way screens are: `1280×720`.
fn size_of(session: &Session, height: u32) -> String {
    let config = &session.deck.config;
    let exact = f64::from(height) * f64::from(config.width) / f64::from(config.height.max(1));
    let width = ((exact / 2.0).round() as u32) * 2;
    format!("{width}×{height}")
}

impl SuitApp {
    /// The window for a PDF. Returns what was answered.
    pub(crate) fn pdf_form(&mut self, ctx: &egui::Context, form: &mut PdfForm) -> Answer {
        let target = self.session.export_path(|stem| format!("{stem}.pdf"));
        let blocked = obstacle(&self.session, &target).or_else(|| pdf_obstacle(&self.session));
        let mut answer = Answer::Pending;
        window("Export PDF").show(ctx, |ui| {
            pages_choice(ui, &mut form.pages);
            ui.add_space(6.0);
            match (&target, &blocked) {
                (_, Some(problem)) => {
                    ui.colored_label(style::WARNING, problem);
                }
                (Ok(path), None) => {
                    ui.weak(format!("Writes {} next to the deck.", file_name(path)));
                }
                (Err(_), None) => {}
            }
            answer = buttons(ui, blocked.is_none());
        });
        if blocked.is_some() {
            // Manim may be about to finish.
            ctx.request_repaint_after(std::time::Duration::from_millis(300));
        }
        if let Answer::Export = answer {
            self.notice = Some(match self.session.export_pdf(form.pages) {
                Ok(path) => format!("Exported to {}", path.display()),
                Err(problem) => problem,
            });
        }
        answer
    }

    /// The window for a website. Returns what was answered.
    pub(crate) fn website_form(&mut self, ctx: &egui::Context, form: &mut WebsiteForm) -> Answer {
        let folder = self.session.website_folder();
        let blocked = obstacle(&self.session, &folder);
        let deck_height = self.session.deck.config.height;
        let mut answer = Answer::Pending;
        window("Export website").show(ctx, |ui| {
            ui.label("Size of the videos");
            ui.horizontal(|ui| {
                let own = format!("{}, as the deck", size_of(&self.session, deck_height));
                ui.radio_value(&mut form.height, None, own);
                for height in [720, 480].into_iter().filter(|&h| h < deck_height) {
                    ui.radio_value(
                        &mut form.height,
                        Some(height),
                        size_of(&self.session, height),
                    );
                }
            });
            ui.weak("Smaller videos render sooner and load faster on phones.");
            ui.add_space(6.0);
            ui.checkbox(&mut form.pdf, "Add a PDF of the slides to download");
            if form.pdf {
                ui.indent("pages", |ui| pages_choice(ui, &mut form.pages));
            }
            let who = match form.locked {
                true => "Anyone with the password can read them.",
                false => "Anyone who opens the website can read them.",
            };
            ui.checkbox(&mut form.notes, "Put my notes on it, shown with N")
                .on_hover_text(who);
            ui.checkbox(&mut form.locked, "Lock it with a password")
                .on_hover_text(
                    "Only those you tell the password can watch the slides, read the notes \
                     or get the PDF: they are encrypted with it, and the page asks for it.",
                );
            if form.locked {
                ui.indent("password", |ui| password_fields(ui, form));
            }
            ui.checkbox(
                &mut form.graphics_card,
                "Encode the videos with the graphics card, if it can",
            )
            .on_hover_text(
                "An NVIDIA, AMD or Intel graphics card turns the pictures into video \
                 several times faster than the processor. Suit tries it first, and uses \
                 the processor where there is none or it fails.",
            );
            ui.add_space(6.0);
            match (&folder, &blocked) {
                (_, Some(problem)) => {
                    ui.colored_label(style::WARNING, problem);
                }
                (Ok(path), None) => {
                    ui.weak(format!(
                        "Manim renders every slide into the folder {} next to the deck. \
                         That takes a while; you can go on editing meanwhile.",
                        file_name(path)
                    ));
                }
                (Err(_), None) => {}
            }
            let ready = blocked.is_none() && self.website.is_none();
            answer = buttons(ui, ready && form.password_problem().is_none());
        });
        if let (Answer::Export, Ok(folder)) = (&answer, folder) {
            self.website_choices = Some((folder.clone(), form.clone()));
            self.start_website(folder, form.clone());
        }
        answer
    }

    /// The choices the website of this deck was last made with, or the usual ones.
    pub(crate) fn website_choices(&self) -> WebsiteForm {
        match (&self.website_choices, self.session.website_folder()) {
            (Some((made, form)), Ok(folder)) if *made == folder => form.clone(),
            _ => WebsiteForm::default(),
        }
    }

    fn start_website(&mut self, folder: PathBuf, form: WebsiteForm) {
        let Some(sidecar) = self.sidecar.clone() else {
            self.notice = Some("There is no Manim here to render the slides with.".to_owned());
            return;
        };
        let choices = WebsiteChoices {
            height: form.height,
            notes: form.notes,
            pdf: form.pdf.then_some(form.pages),
            processor_only: !form.graphics_card,
            password: form.locked.then_some(form.password),
        };
        match self.session.website(folder, choices, sidecar) {
            Ok(request) => {
                self.website = Some(Job::start(request));
                self.made_website = None;
                self.notice = None;
            }
            Err(problem) => self.notice = Some(problem),
        }
    }

    /// The website being made, in the bar at the bottom: how far it has got, and a way to stop it.
    /// Once it is done, where it went and a way to look at it.
    pub(crate) fn website_progress(&mut self, ui: &mut egui::Ui) {
        if let Some(job) = &self.website
            && let Some(outcome) = job.poll()
        {
            self.website = None;
            match outcome {
                Ok(report) => {
                    let megabytes = report.bytes as f64 / 1e6;
                    let locked = match report.locked {
                        true => ", locked with its password",
                        false => "",
                    };
                    let mut said = format!(
                        "Website written to {}, next to the deck{locked} ({megabytes:.1} MB).",
                        file_name(&report.folder)
                    );
                    if report.bytes > VERCEL_FREE {
                        said.push_str(
                            " That is more than Vercel's free plan takes in one upload; \
                                 smaller videos make it smaller.",
                        );
                    }
                    self.notice = Some(said);
                    self.made_website = Some(Made {
                        folder: report.folder,
                        locked: report.locked,
                    });
                }
                Err(problem) => self.notice = Some(format!("Website not written: {problem}")),
            }
        }
        if let Some(job) = &self.website {
            let progress = job.progress();
            ui.spinner();
            let doing = match progress.done {
                Some(done) => format!("Website: {} {:.0}%", progress.doing, done * 100.0),
                None => format!("Website: {}…", progress.doing),
            };
            ui.weak(doing);
            let stop = egui::Button::new("Stop").small();
            if ui
                .add_enabled(!job.is_stopping(), stop)
                .on_hover_text("Stop making the website. The folder stays as it was.")
                .clicked()
            {
                job.stop();
            }
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(250));
            ui.separator();
        }
        if let Some(made) = self.made_website.clone()
            && self.notice.is_some()
            && ui
                .small_button("Watch it")
                .on_hover_text("Open the website in your browser")
                .clicked()
            && let Err(problem) = watch(&made)
        {
            self.notice = Some(problem);
        }
    }
}

/// The two fields of a website's password, and what is to be known about it.
fn password_fields(ui: &mut egui::Ui, form: &mut WebsiteForm) {
    egui::Grid::new("website password")
        .num_columns(2)
        .spacing([8.0, 4.0])
        .show(ui, |ui| {
            for (label, text) in [("Password", &mut form.password), ("Again", &mut form.again)] {
                let label = ui.label(label);
                let field = egui::TextEdit::singleline(text)
                    .password(true)
                    .desired_width(200.0);
                ui.add(field).labelled_by(label.id);
                ui.end_row();
            }
        });
    let typed = !form.password.is_empty() && !form.again.is_empty();
    if let Some(problem) = form.password_problem().filter(|_| typed) {
        ui.colored_label(style::WARNING, problem);
    } else if typed && form.password.chars().count() < SHORT_PASSWORD {
        ui.colored_label(
            style::WARNING,
            "A short password can be found by trying many; one of several words is safer.",
        );
    }
    ui.weak(
        "The slides, the notes and the PDF are encrypted with it. Nobody can get it back \
         if it is lost: export again with a new one.",
    );
}

/// Opens a website made in the browser: from the disk, or from a web server of this
/// computer's own if it is locked, as a browser reads a locked one only from there.
fn watch(made: &Made) -> Result<(), String> {
    match made.locked {
        false => open_with_the_system(made.folder.join("index.html")),
        true => {
            let address = serve::serve(&made.folder)
                .map_err(|e| format!("Could not show the website on this computer: {e}"))?;
            open_with_the_system(address)
        }
    }
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

/// Opens `page` with what the system opens it with: a web page in the browser, a folder
/// in the file manager.
pub(crate) fn open_with_the_system(page: impl AsRef<std::ffi::OsStr>) -> Result<(), String> {
    let page = page.as_ref();
    let mut command = if cfg!(windows) {
        let mut command = std::process::Command::new("cmd");
        command.args(["/C", "start", ""]);
        command
    } else if cfg!(target_os = "macos") {
        std::process::Command::new("open")
    } else {
        std::process::Command::new("xdg-open")
    };
    let mut opened = command.arg(page).spawn().map_err(|e| {
        let page = page.to_string_lossy();
        format!("Could not open it ({e}). Open {page} yourself.")
    })?;
    // It hands the page on and leaves; somebody has to see it go.
    std::thread::spawn(move || opened.wait());
    Ok(())
}
