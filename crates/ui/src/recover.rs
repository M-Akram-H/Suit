//! What a Suit that ended without closing left behind, offered back when Suit starts.

use std::time::SystemTime;

use eframe::egui::{self, Align2, RichText};

use crate::SuitApp;

/// How long ago `when` was, the way people say it.
fn ago(when: SystemTime) -> String {
    let seconds = SystemTime::now()
        .duration_since(when)
        .map_or(0, |since| since.as_secs());
    let (count, unit) = match seconds {
        0..60 => return "less than a minute ago".to_owned(),
        60..3600 => (seconds / 60, "minute"),
        3600..86_400 => (seconds / 3600, "hour"),
        _ => (seconds / 86_400, "day"),
    };
    let plural = if count == 1 { "" } else { "s" };
    format!("{count} {unit}{plural} ago")
}

/// What was answered about one deck.
enum Answer {
    Restore(usize),
    Discard(usize),
    Later,
}

impl SuitApp {
    /// The window that offers back what was left behind, while there is something.
    pub(crate) fn recover(&mut self, ctx: &egui::Context) {
        if self.left_behind.is_empty() {
            return;
        }
        let mut answer = None;
        egui::Window::new("Restore unsaved work")
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.label(match self.left_behind.len() {
                    1 => {
                        "Suit closed without saving this deck: it crashed, or the computer \
                          was turned off."
                    }
                    _ => {
                        "Suit closed without saving these decks: it crashed, or the \
                          computer was turned off."
                    }
                });
                ui.add_space(8.0);
                for (index, deck) in self.left_behind.iter().enumerate() {
                    ui.group(|ui| {
                        ui.set_min_width(420.0);
                        ui.label(RichText::new(deck.title()).strong());
                        let slides = match deck.slides {
                            1 => "1 slide".to_owned(),
                            count => format!("{count} slides"),
                        };
                        ui.weak(format!("{slides} · changed {}", ago(deck.written)));
                        if let Some(path) = &deck.path {
                            ui.add(
                                egui::Label::new(RichText::new(path.display().to_string()).weak())
                                    .wrap(),
                            );
                        }
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            let restore = egui::Button::new(RichText::new("Restore").strong());
                            if ui
                                .add(restore)
                                .on_hover_text(
                                    "Open the deck as it was, with its changes still to be saved",
                                )
                                .clicked()
                            {
                                answer = Some(Answer::Restore(index));
                            }
                            if ui
                                .button("Discard")
                                .on_hover_text("Throw these changes away for good")
                                .clicked()
                            {
                                answer = Some(Answer::Discard(index));
                            }
                        });
                    });
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui
                        .button("Decide later")
                        .on_hover_text("Keep them, and ask again the next time Suit starts")
                        .clicked()
                    {
                        answer = Some(Answer::Later);
                    }
                });
            });
        match answer {
            Some(Answer::Restore(index)) => {
                let deck = self.left_behind.remove(index);
                match deck.restore() {
                    Ok(session) => {
                        self.open(session, ctx);
                        // Kept again from now on, as this Suit's own.
                        deck.discard();
                        self.notice = Some(format!(
                            "Restored {}. Save it to keep the changes.",
                            deck.title()
                        ));
                    }
                    Err(problem) => self.notice = Some(problem),
                }
            }
            Some(Answer::Discard(index)) => self.left_behind.remove(index).discard(),
            Some(Answer::Later) => self.left_behind.clear(),
            None => {}
        }
    }
}
