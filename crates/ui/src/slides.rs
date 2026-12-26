//! The slides, down the left: a picture of what each rests on, its name and its length.

use eframe::egui::{self, Align2, Color32, FontId, Rect, Sense, Stroke, StrokeKind, pos2, vec2};

use crate::{
    SuitApp,
    canvas::{Cached, Frame, rasterize},
    style::{self, UV},
    theme::{self, icon},
};

impl SuitApp {
    pub(crate) fn slides(&mut self, ui: &mut egui::Ui) {
        theme::heading(ui, "Slides");
        ui.horizontal(|ui| {
            if theme::tool(
                ui,
                icon::PLUS,
                "Add slide",
                "Put a new slide after this one",
            )
            .clicked()
            {
                self.session.add_slide();
            }

            let (first, last) = (
                self.session.slide == 0,
                self.session.slide + 1 >= self.session.deck.slides.len(),
            );
            if style::arrow(ui, !first, "↑", "Move slide earlier") {
                self.session.move_slide(false);
            }
            if style::arrow(ui, !last, "↓", "Move slide later") {
                self.session.move_slide(true);
            }
        });
        ui.add_space(2.0);

        let Self {
            session,
            thumbnails,
            ..
        } = self;
        thumbnails.resize_with(session.deck.slides.len(), Cached::default);
        let frame = Frame::of(&session.deck.config);
        let fps = f64::from(session.deck.config.fps);
        let mut chosen = None;
        egui::ScrollArea::vertical()
            .auto_shrink(false)
            .show(ui, |ui| {
                let slides = session.deck.slides.iter().zip(thumbnails.iter_mut());
                for (index, (slide, thumbnail)) in slides.enumerate() {
                    let width = ui.available_width();
                    let picture = vec2(width - 12.0, (width - 12.0) / frame.aspect());
                    let (rect, response) =
                        ui.allocate_exact_size(vec2(width, picture.y + 34.0), Sense::click());
                    let selected = index == session.slide;
                    style::as_button(
                        &response,
                        selected,
                        &format!("Slide {}: {}", index + 1, slide.title),
                    );
                    let p = theme::of(ui);
                    let painter = ui.painter_at(rect);
                    if selected {
                        painter.rect_filled(rect, 10.0, p.accent_bg);
                    } else if response.hovered() {
                        painter.rect_filled(rect, 10.0, p.hover);
                    }

                    // The picture is what the slide rests on once it has played.
                    let picture_rect = Rect::from_min_size(rect.min + vec2(6.0, 6.0), picture);
                    let pixels = ui.ctx().pixels_per_point();
                    let size =
                        [picture.x * pixels, picture.y * pixels].map(|side| side.round() as u32);
                    let texture = thumbnail.get(
                        ui.ctx(),
                        &format!("slide-{index}"),
                        (session.generation, size),
                        || {
                            let rest = session.snapshots.last_of(index);
                            let drawn = rest.into_iter().flat_map(|snapshot| &snapshot.drawn);
                            rasterize(drawn, frame, session.deck.config.background, size, None)
                        },
                    );
                    painter.image(texture, picture_rect, UV, Color32::WHITE);
                    let outline = match selected {
                        true => Stroke::new(2.0, p.accent),
                        false => Stroke::new(1.0, p.border),
                    };
                    painter.rect_stroke(picture_rect, 6.0, outline, StrokeKind::Outside);

                    let baseline = picture_rect.bottom() + 14.0;
                    let (number, text) = match selected {
                        true => (p.accent_text, p.accent_text),
                        false => (p.weak, p.text),
                    };
                    let shown = painter.text(
                        pos2(rect.left() + 8.0, baseline),
                        Align2::LEFT_CENTER,
                        (index + 1).to_string(),
                        FontId::proportional(12.0),
                        number,
                    );
                    let length = session
                        .checked
                        .slides
                        .get(index)
                        .map_or(0, |report| report.frames + report.gap_frames);
                    let weak = p.weak;
                    let right = painter.text(
                        pos2(rect.right() - 8.0, baseline),
                        Align2::RIGHT_CENTER,
                        style::seconds(f64::from(length) / fps),
                        FontId::proportional(12.0),
                        weak,
                    );
                    let problems = session.problems().filter(|d| d.slide == index);
                    let mut end = right.left();
                    if let Some(color) = style::worst(problems) {
                        let warning = painter.text(
                            pos2(right.left() - 6.0, baseline),
                            Align2::RIGHT_CENTER,
                            icon::WARNING_CIRCLE,
                            FontId::new(14.0, egui::FontFamily::Name(theme::ICONS.into())),
                            color,
                        );
                        end = warning.left();
                    }
                    // The title has what is left between the number and the length.
                    let start = shown.right() + 7.0;
                    let looping = if slide.config.looping { 19.0 } else { 0.0 };
                    let mut title = egui::text::LayoutJob::simple_singleline(
                        slide.title.clone(),
                        FontId::new(13.0, egui::FontFamily::Name(theme::MEDIUM.into())),
                        text,
                    );
                    let room = (end - 6.0 - looping - start).max(0.0);
                    title.wrap = egui::text::TextWrapping::truncate_at_width(room);
                    let title = painter.layout_job(title);
                    let width = title.size().x;
                    let top = baseline - title.size().y / 2.0;
                    painter.galley(pos2(start, top), title, text);
                    if slide.config.looping {
                        painter.text(
                            pos2(start + width + 6.0, baseline),
                            Align2::LEFT_CENTER,
                            icon::REPEAT,
                            FontId::new(13.0, egui::FontFamily::Name(theme::ICONS.into())),
                            p.weak,
                        );
                    }
                    if response.clicked() {
                        chosen = Some(index);
                    }
                    ui.add_space(2.0);
                }
            });
        if let Some(index) = chosen {
            session.select(index, None);
            self.picked = None;
        }
    }
}
