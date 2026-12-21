//! Telling the person about a newer Suit, and installing it when they ask: a quiet strip
//! under the tools while there is something to say, and two entries in the menu.
//!
//! Suit asks GitHub once a day, unless the person turned that off, and whenever they choose
//! **Check for updates** in the menu. With a newer version found, **Download and install**
//! downloads it while they go on working; once it is there, Suit saves or asks about
//! unsaved changes, installs it, closes, and starts again with the same deck.

use std::{
    path::PathBuf,
    sync::{
        Arc,
        mpsc::{self, Receiver, TryRecvError},
    },
    thread,
};

use eframe::egui::{self, RichText};
use suit_update::{Install, Progress, Release, Schedule, Version};

use crate::{
    SuitApp,
    bar::AfterDiscard,
    theme::{self, icon},
};

/// Updating Suit: how it was installed, and how far an update has come.
pub struct Updates {
    /// Suit's own folder, where it notes when it last asked and which deck to open again.
    /// `None` keeps nothing (the tests).
    own: Option<PathBuf>,
    install: Install,
    /// Whether Suit asks by itself once a day.
    pub(crate) automatic: bool,
    /// Whether this run has asked by itself yet.
    started: bool,
    pub(crate) state: State,
}

/// How far an update has come.
pub(crate) enum State {
    /// Nothing to say.
    Quiet,
    /// GitHub is being asked. `asked`: the person asked, and wants an answer either way.
    Checking {
        answer: Receiver<Result<Release, String>>,
        asked: bool,
    },
    /// A newer version is there to be had.
    Offered(Release),
    Downloading {
        release: Release,
        progress: Arc<Progress>,
        done: Receiver<Result<PathBuf, String>>,
    },
    /// Downloaded, waiting for unsaved changes to be dealt with.
    Downloaded { release: Release, file: PathBuf },
    Installing {
        release: Release,
        done: Receiver<Result<(), String>>,
    },
    Failed {
        release: Option<Release>,
        problem: String,
    },
    /// Put off until Suit is next started.
    Later,
}

impl Updates {
    pub fn new(own: Option<PathBuf>, install: Install) -> Updates {
        Updates {
            own,
            install,
            automatic: true,
            started: false,
            state: State::Quiet,
        }
    }

    fn schedule(&self) -> Option<Schedule> {
        self.own.as_deref().map(Schedule::in_folder)
    }
}

impl SuitApp {
    /// Offers updates to Suit, installed as `install`, keeping what it notes for that in
    /// Suit's own folder `own`.
    pub fn checking_for_updates(mut self, own: Option<PathBuf>, install: Install) -> SuitApp {
        let mut updates = Updates::new(own, install);
        if let Some(preferences) = &self.preferences {
            updates.automatic = preferences.check_updates();
        }
        self.updates = Some(updates);
        self
    }

    /// Starts with `release` offered, as if GitHub had just said it is the newest, to a Suit
    /// installed as `install`: for the tests, which ask nobody.
    pub fn with_update_offered(mut self, release: Release, install: Install) -> SuitApp {
        let mut updates = Updates::new(None, install);
        updates.started = true;
        updates.state = State::Offered(release);
        self.updates = Some(updates);
        self
    }

    /// The same, with `release` downloaded to `file` already (for the tests).
    pub fn with_update_downloaded(
        mut self,
        release: Release,
        install: Install,
        file: PathBuf,
    ) -> SuitApp {
        let mut updates = Updates::new(None, install);
        updates.started = true;
        updates.state = State::Downloaded { release, file };
        self.updates = Some(updates);
        self
    }

    /// Asks GitHub for the newest Suit, in the background. `asked`: the person asked, so
    /// the answer is said even when there is nothing newer.
    pub(crate) fn check_for_updates(&mut self, ctx: &egui::Context, asked: bool) {
        let Some(updates) = &mut self.updates else {
            return;
        };
        if matches!(
            updates.state,
            State::Downloading { .. } | State::Installing { .. } | State::Checking { .. }
        ) {
            return;
        }
        let (tell, answer) = mpsc::channel();
        let ctx = ctx.clone();
        thread::spawn(move || {
            let _ = tell.send(suit_update::latest());
            ctx.request_repaint();
        });
        updates.state = State::Checking { answer, asked };
        if asked {
            self.notice = Some("Asking GitHub for the newest Suit…".to_owned());
        }
    }

    /// Turns asking once a day on or off, and remembers it.
    pub(crate) fn set_automatic_updates(&mut self, on: bool) {
        if let Some(updates) = &mut self.updates {
            updates.automatic = on;
        }
        if let Some(preferences) = &mut self.preferences {
            preferences.set_check_updates(on);
        }
    }

    /// Moves an update along: asks once a day, and takes what the work in the background
    /// has come to.
    pub(crate) fn follow_updates(&mut self, ctx: &egui::Context) {
        let Some(updates) = &mut self.updates else {
            return;
        };
        if !updates.started {
            updates.started = true;
            let due = updates.schedule().is_some_and(|schedule| schedule.due());
            if updates.automatic && due {
                self.check_for_updates(ctx, false);
            }
            return;
        }
        // What is to happen once the state is put back, and `self` is free again.
        let mut install_now = false;
        let state = std::mem::replace(&mut updates.state, State::Quiet);
        updates.state = match state {
            State::Checking { answer, asked } => match answer.try_recv() {
                Err(TryRecvError::Empty) => State::Checking { answer, asked },
                Err(TryRecvError::Disconnected) => State::Quiet,
                Ok(Ok(release)) => {
                    if let Some(schedule) = updates.schedule() {
                        schedule.asked_now();
                    }
                    let running = Version::running();
                    if release.version > running {
                        if asked {
                            self.notice = None;
                        }
                        State::Offered(release)
                    } else {
                        if asked {
                            self.notice =
                                Some(format!("Suit {running} is the newest version there is."));
                        }
                        State::Quiet
                    }
                }
                // Offline, say: when Suit asked by itself, that is no news. It asks again
                // next time it starts.
                Ok(Err(problem)) => {
                    if asked {
                        self.notice = Some(format!("Suit could not check for updates. {problem}"));
                    }
                    State::Quiet
                }
            },
            State::Downloading {
                release,
                progress,
                done,
            } => match done.try_recv() {
                Err(TryRecvError::Empty) => State::Downloading {
                    release,
                    progress,
                    done,
                },
                Err(TryRecvError::Disconnected) => State::Offered(release),
                // Stopped on purpose: offered again, with nothing to say.
                Ok(Err(_)) if progress.stopped() => State::Offered(release),
                Ok(Err(problem)) => State::Failed {
                    release: Some(release),
                    problem,
                },
                Ok(Ok(file)) => {
                    install_now = true;
                    State::Downloaded { release, file }
                }
            },
            State::Installing { release, done } => match done.try_recv() {
                Err(TryRecvError::Empty) => State::Installing { release, done },
                Ok(Ok(())) => {
                    // What finishes the update waits for Suit to close, or has started the
                    // new one already.
                    self.leaving = true;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    State::Quiet
                }
                Ok(Err(problem)) => {
                    // No new Suit comes, so nothing is to open the deck again.
                    if let Some(own) = &updates.own {
                        suit_update::take_restart(own);
                    }
                    State::Failed {
                        release: Some(release),
                        problem,
                    }
                }
                Err(TryRecvError::Disconnected) => State::Failed {
                    release: Some(release),
                    problem: "The update stopped before it was installed.".to_owned(),
                },
            },
            other => other,
        };
        if matches!(
            updates.state,
            State::Checking { .. } | State::Downloading { .. } | State::Installing { .. }
        ) {
            ctx.request_repaint_after(std::time::Duration::from_millis(250));
        }
        // Never in the middle of a presentation, nor over a question being asked: then the
        // strip waits for a click on Restart and install.
        if install_now && self.presenting.is_none() && self.dialog.is_none() {
            self.leave(AfterDiscard::Update, ctx);
        }
    }

    /// Downloads the update offered, in the background.
    fn download_update(&mut self, ctx: &egui::Context) {
        let Some(updates) = &mut self.updates else {
            return;
        };
        let State::Offered(release) = std::mem::replace(&mut updates.state, State::Quiet) else {
            return;
        };
        let Some(file) = updates.install.file(&release).cloned() else {
            updates.state = State::Offered(release);
            return;
        };
        let folder = updates.install.download_folder();
        // A folder of Suit's own, not the person's: what an update before left there goes.
        let own_folder = !matches!(updates.install, Install::AppImage { .. });
        let progress = Arc::new(Progress::default());
        let (tell, done) = mpsc::channel();
        let (following, ctx) = (progress.clone(), ctx.clone());
        thread::spawn(move || {
            if own_folder {
                let _ = std::fs::remove_dir_all(&folder);
            }
            let _ = tell.send(suit_update::download(&file, &folder, &following));
            ctx.request_repaint();
        });
        updates.state = State::Downloading {
            release,
            progress,
            done,
        };
    }

    /// Installs the update downloaded, once unsaved changes have been saved or thrown away:
    /// notes the deck to open again, and starts the installing in the background.
    pub(crate) fn install_update(&mut self) {
        let deck = self.session.path.clone();
        let Some(updates) = &mut self.updates else {
            return;
        };
        let State::Downloaded { release, file } =
            std::mem::replace(&mut updates.state, State::Quiet)
        else {
            return;
        };
        if let Some(own) = &updates.own
            && let Err(problem) = suit_update::note_restart(own, deck.as_deref(), release.version)
        {
            // The update can go on: only the deck is not opened again by itself.
            eprintln!("suit: {problem}");
        }
        let (tell, done) = mpsc::channel();
        let install = updates.install.clone();
        let to = release.version;
        thread::spawn(move || {
            let _ = tell.send(install.install(&file, to));
        });
        updates.state = State::Installing { release, done };
    }

    /// The strip that tells of an update, under the tools, while there is one to tell of.
    pub(crate) fn update_strip(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        let Some(updates) = &self.updates else {
            return;
        };
        if matches!(
            updates.state,
            State::Quiet | State::Later | State::Checking { .. }
        ) {
            return;
        }
        let p = theme::of(ui);
        let frame = egui::Frame::new()
            .fill(p.accent_bg)
            .inner_margin(egui::Margin::symmetric(14, 5));
        egui::Panel::top("update")
            .frame(frame)
            .show_separator_line(false)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.set_min_height(26.0);
                    ui.label(theme::glyph(icon::ARROW_CIRCLE_UP).color(p.accent));
                    self.update_strip_contents(ctx, ui);
                });
            });
    }

    fn update_strip_contents(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        let p = theme::of(ui);
        let Some(updates) = &self.updates else {
            return;
        };
        let running = Version::running();
        let say = |ui: &mut egui::Ui, text: String| {
            ui.label(RichText::new(text).color(p.accent_text));
        };
        let page = |ui: &mut egui::Ui, release: &Release, label: &str| {
            if ui.link(label).clicked() {
                ui.ctx().open_url(egui::OpenUrl::new_tab(&release.page));
            }
        };
        enum Do {
            Download,
            Stop,
            Install,
            Later,
        }
        let mut wish = None;
        match &updates.state {
            State::Offered(release) => {
                say(
                    ui,
                    format!("Suit {} is available. This is {running}.", release.version),
                );
                page(ui, release, "What's new");
                let file = updates.install.file(release);
                match (updates.install.why_not(), file) {
                    (None, Some(file)) => {
                        let size = file.size as f64 / f64::from(1 << 20);
                        if ui
                            .button(format!("Download and install ({size:.0} MB)"))
                            .on_hover_text(
                                "Suit downloads the update while you go on working. Then it \
                                 saves your deck or asks about unsaved changes, installs the \
                                 update, and starts again with the same deck.",
                            )
                            .clicked()
                        {
                            wish = Some(Do::Download);
                        }
                    }
                    (why_not, _) => {
                        let why = why_not.unwrap_or_else(|| {
                            "This release has no installer for this computer.".to_owned()
                        });
                        if ui.button("Download page").on_hover_text(why).clicked() {
                            ui.ctx().open_url(egui::OpenUrl::new_tab(&release.page));
                        }
                    }
                }
            }
            State::Downloading {
                release, progress, ..
            } => {
                let (done, whole) = progress.bytes();
                let mb = |bytes: u64| bytes as f64 / f64::from(1 << 20);
                say(ui, format!("Downloading Suit {}…", release.version));
                ui.add(
                    egui::ProgressBar::new(progress.fraction())
                        .fill(p.accent)
                        .desired_width(200.0)
                        .text(format!("{:.0} of {:.0} MB", mb(done), mb(whole))),
                );
                ui.label(RichText::new("Suit restarts once it is downloaded.").color(p.weak));
                if ui.button("Stop").clicked() {
                    wish = Some(Do::Stop);
                }
            }
            State::Downloaded { release, .. } => {
                say(ui, format!("Suit {} is downloaded.", release.version));
                if ui
                    .button("Restart and install")
                    .on_hover_text("Suit closes, is updated, and starts again with this deck.")
                    .clicked()
                {
                    wish = Some(Do::Install);
                }
            }
            State::Installing { release, .. } => {
                ui.spinner();
                say(
                    ui,
                    format!(
                        "Installing Suit {}. Suit closes and starts again by itself.",
                        release.version
                    ),
                );
            }
            State::Failed { release, problem } => {
                say(ui, format!("The update did not work. {problem}"));
                if let Some(release) = release {
                    page(ui, release, "Download it by hand");
                }
            }
            State::Quiet | State::Later | State::Checking { .. } => {}
        }
        let closable = !matches!(updates.state, State::Installing { .. });
        if closable {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if theme::icon_button(ui, icon::X, "Not now")
                    .on_hover_text("Not now: Suit tells of it again tomorrow.")
                    .clicked()
                {
                    wish = Some(Do::Later);
                }
            });
        }
        match wish {
            Some(Do::Download) => self.download_update(ctx),
            Some(Do::Stop) => {
                if let Some(Updates {
                    state: State::Downloading { progress, .. },
                    ..
                }) = &self.updates
                {
                    progress.stop();
                }
            }
            Some(Do::Install) => self.leave(AfterDiscard::Update, ctx),
            Some(Do::Later) => {
                if let Some(updates) = &mut self.updates {
                    if let State::Downloading { progress, .. } = &updates.state {
                        progress.stop();
                    }
                    updates.state = State::Later;
                }
            }
            None => {}
        }
    }

    /// The menu's entries for updates: asking now, and whether to ask each day.
    pub(crate) fn update_menu_items(&mut self, ui: &mut egui::Ui) {
        let Some(updates) = &self.updates else {
            return;
        };
        let mut automatic = updates.automatic;
        if theme::menu_item(ui, icon::ARROWS_CLOCKWISE, "Check for updates")
            .on_hover_text(format!(
                "Ask GitHub whether there is a newer Suit than this one, {}",
                Version::running()
            ))
            .clicked()
        {
            self.check_for_updates(ui.ctx(), true);
            ui.close();
        }
        if ui
            .checkbox(&mut automatic, "Check for updates each day")
            .on_hover_text(
                "Once a day, when Suit starts, it asks GitHub whether there is a newer \
                 version, and says so here if there is. Nothing about you or your decks is \
                 sent.",
            )
            .changed()
        {
            self.set_automatic_updates(automatic);
        }
    }
}
