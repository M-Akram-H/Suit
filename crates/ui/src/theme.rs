//! The look of the window, after ArtCraft's PdfCraft: a light theme and a dark one, Inter
//! for words, Phosphor's thin line icons, quiet surfaces, and one blue for what is chosen.
//!
//! Every colour the panels paint themselves comes from a [`Palette`], so that both themes
//! hold together; egui's own widgets get theirs from the [`egui::Style`] made from it.

use std::sync::Arc;

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, Response,
    RichText, Sense, Shadow, Stroke, StrokeKind, TextStyle, Theme, ThemePreference, Vec2, vec2,
};
use serde::{Deserialize, Serialize};
use suit_core::Rgba;

use crate::omarchy::Scheme;

/// Phosphor's icons, by name: `icon::PLAY`.
pub use egui_phosphor::regular as icon;

/// Every colour the window uses, for one theme.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    /// The strip with the deck's tab, above everything.
    pub chrome: Color32,
    /// Panels, menus and windows.
    pub panel: Color32,
    /// The slides down the left, a shade off the panels.
    pub side: Color32,
    /// What the slide sits on.
    pub backdrop: Color32,
    /// Cards on a panel: a step, a slide, a group of settings.
    pub card: Color32,
    pub border: Color32,
    pub border_strong: Color32,
    pub text: Color32,
    /// Supporting words.
    pub weak: Color32,
    /// What is chosen: the selected slide and step, the picked object, focus.
    pub accent: Color32,
    /// A wash of the accent, behind what is chosen.
    pub accent_bg: Color32,
    /// Words on that wash.
    pub accent_text: Color32,
    /// Behind what the pointer is over.
    pub hover: Color32,
    /// Behind what is being pressed.
    pub pressed: Color32,
    /// The one strongest button of a view, and the words on it.
    pub primary: Color32,
    pub on_primary: Color32,
    pub error: Color32,
    pub warning: Color32,
    pub success: Color32,
}

pub const LIGHT: Palette = Palette {
    chrome: Color32::from_rgb(0xF3, 0xF3, 0xF1),
    panel: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    side: Color32::from_rgb(0xFA, 0xFA, 0xF8),
    backdrop: Color32::from_rgb(0xEC, 0xEC, 0xE9),
    card: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    border: Color32::from_rgb(0xE3, 0xE3, 0xDF),
    border_strong: Color32::from_rgb(0xCF, 0xCF, 0xCA),
    text: Color32::from_rgb(0x1D, 0x1D, 0x1B),
    weak: Color32::from_rgb(0x6B, 0x6B, 0x66),
    accent: Color32::from_rgb(0x2F, 0x7F, 0xCF),
    accent_bg: Color32::from_rgb(0xE8, 0xF1, 0xFB),
    accent_text: Color32::from_rgb(0x0C, 0x44, 0x7C),
    hover: Color32::from_rgb(0xF0, 0xF0, 0xEE),
    pressed: Color32::from_rgb(0xE4, 0xE4, 0xE1),
    primary: Color32::from_rgb(0x1D, 0x1D, 0x1B),
    on_primary: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    error: Color32::from_rgb(0xC8, 0x3A, 0x3A),
    warning: Color32::from_rgb(0xA8, 0x6A, 0x0C),
    success: Color32::from_rgb(0x2E, 0x7D, 0x4F),
};

pub const DARK: Palette = Palette {
    chrome: Color32::from_rgb(0x16, 0x16, 0x18),
    panel: Color32::from_rgb(0x1E, 0x1E, 0x20),
    side: Color32::from_rgb(0x1A, 0x1A, 0x1C),
    backdrop: Color32::from_rgb(0x12, 0x12, 0x13),
    card: Color32::from_rgb(0x25, 0x25, 0x28),
    border: Color32::from_rgb(0x2E, 0x2E, 0x31),
    border_strong: Color32::from_rgb(0x3C, 0x3C, 0x40),
    text: Color32::from_rgb(0xE8, 0xE8, 0xE6),
    weak: Color32::from_rgb(0x9A, 0x9A, 0x97),
    accent: Color32::from_rgb(0x4A, 0x9B, 0xE0),
    accent_bg: Color32::from_rgb(0x1F, 0x2A, 0x35),
    accent_text: Color32::from_rgb(0x9C, 0xCB, 0xF2),
    hover: Color32::from_rgb(0x2A, 0x2A, 0x2D),
    pressed: Color32::from_rgb(0x34, 0x34, 0x38),
    primary: Color32::from_rgb(0xE8, 0xE8, 0xE6),
    on_primary: Color32::from_rgb(0x16, 0x16, 0x18),
    error: Color32::from_rgb(0xF0, 0x6A, 0x6A),
    warning: Color32::from_rgb(0xE8, 0xB8, 0x4A),
    success: Color32::from_rgb(0x5B, 0xC0, 0x8A),
};

/// What the canvas marks on the slide itself, whatever the theme: the slide has the deck's
/// own background, mostly black, so these are bright. What the selected step works on:
pub const ON_SLIDE_CHOSEN: Color32 = Color32::from_rgb(0x58, 0xC4, 0xDD);
/// And the object picked on the canvas.
pub const ON_SLIDE_PICKED: Color32 = Color32::from_rgb(0xE8, 0xB8, 0x4A);

/// Words on the slide itself, such as the hint on an empty one.
pub const ON_SLIDE_WORDS: Color32 = Color32::from_gray(0x8C);

/// `color` for words on a slide with this background, whatever the theme: as it is where
/// it can be read there, else lighter or darker.
pub fn on_slide(color: Color32, background: Rgba) -> Color32 {
    readable(color, opaque(background), 4.5)
}

/// A quiet reminder over the slide or over the black beside it while presenting.
pub fn faint_on(background: Rgba) -> Color32 {
    match furthest(opaque(background)) {
        Color32::WHITE => Color32::from_white_alpha(90),
        _ => Color32::from_black_alpha(120),
    }
}

fn opaque(Rgba([r, g, b, _]): Rgba) -> Color32 {
    Color32::from_rgb(r, g, b)
}

/// `from`, moved `amount` of the way to `to`.
pub(crate) fn mix(from: Color32, to: Color32, amount: f32) -> Color32 {
    let part = |from: u8, to: u8| {
        (f32::from(from) + (f32::from(to) - f32::from(from)) * amount).round() as u8
    };
    Color32::from_rgb(
        part(from.r(), to.r()),
        part(from.g(), to.g()),
        part(from.b(), to.b()),
    )
}

/// The relative luminance of a colour, as WCAG defines it.
pub(crate) fn luminance(color: Color32) -> f32 {
    let linear = |part: u8| {
        let part = f32::from(part) / 255.0;
        match part <= 0.040_45 {
            true => part / 12.92,
            false => ((part + 0.055) / 1.055).powf(2.4),
        }
    };
    0.2126 * linear(color.r()) + 0.7152 * linear(color.g()) + 0.0722 * linear(color.b())
}

/// The WCAG contrast of two colours, from 1 to 21.
pub(crate) fn contrast(a: Color32, b: Color32) -> f32 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// Black or white, whichever stands out more from `behind`.
pub(crate) fn furthest(behind: Color32) -> Color32 {
    match contrast(Color32::WHITE, behind) > contrast(Color32::BLACK, behind) {
        true => Color32::WHITE,
        false => Color32::BLACK,
    }
}

/// `color`, moved towards black or white until it has `least` contrast on `behind`, or
/// as much as there is to be had.
pub(crate) fn readable(color: Color32, behind: Color32, least: f32) -> Color32 {
    let end = furthest(behind);
    (0..=20)
        .map(|step| mix(color, end, step as f32 / 20.0))
        .find(|moved| contrast(*moved, behind) >= least)
        .unwrap_or(end)
}

/// The palette of the theme `ui` is drawn in.
pub fn of(ui: &egui::Ui) -> Palette {
    match follows(ui.ctx()) {
        Some(palette) => palette,
        None => *palette(ui.visuals().dark_mode),
    }
}

/// The palette of the theme `ctx` is drawn in.
pub fn current(ctx: &egui::Context) -> Palette {
    follows(ctx).unwrap_or_else(|| *palette(ctx.global_style().visuals.dark_mode))
}

/// Suit's own light or dark palette.
pub fn palette(dark: bool) -> &'static Palette {
    match dark {
        true => &DARK,
        false => &LIGHT,
    }
}

/// Under which the context keeps the palette of a theme of the desktop's.
fn followed() -> egui::Id {
    egui::Id::new("suit-followed-palette")
}

fn follows(ctx: &egui::Context) -> Option<Palette> {
    ctx.data(|data| data.get_temp(followed()))
}

/// Draws the window in the colours of `scheme`, a theme of the desktop's.
pub fn follow(ctx: &egui::Context, scheme: &Scheme) {
    let (theme, preference) = match scheme.dark {
        true => (Theme::Dark, ThemePreference::Dark),
        false => (Theme::Light, ThemePreference::Light),
    };
    ctx.data_mut(|data| data.insert_temp(followed(), scheme.palette));
    ctx.set_style_of(theme, style(scheme.dark, &scheme.palette));
    ctx.set_theme(preference);
}

/// Goes back to Suit's own colours.
pub fn unfollow(ctx: &egui::Context) {
    if follows(ctx).is_some() {
        ctx.data_mut(|data| data.remove::<Palette>(followed()));
        set_styles(ctx);
    }
}

fn set_styles(ctx: &egui::Context) {
    ctx.set_style_of(Theme::Light, style(false, &LIGHT));
    ctx.set_style_of(Theme::Dark, style(true, &DARK));
}

/// Inter at its medium weight, for what stands out: names, headings, the chosen tab.
pub const MEDIUM: &str = "inter-medium";
/// And at semibold, for titles.
pub const SEMIBOLD: &str = "inter-semibold";
/// Phosphor's icons alone. Inter has glyphs of its own at some of Phosphor's codepoints,
/// so an icon is never set in the faces words are set in.
pub const ICONS: &str = "icons";

/// The faces the window is written in: Inter for words, Phosphor for icons, Hack (which
/// egui brings) for code and for the signs Inter has not got, egui's own fonts after them.
fn fonts() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    let faces: [(&str, &'static [u8]); 3] = [
        ("inter", include_bytes!("../assets/fonts/Inter-Regular.ttf")),
        (MEDIUM, include_bytes!("../assets/fonts/Inter-Medium.ttf")),
        (
            SEMIBOLD,
            include_bytes!("../assets/fonts/Inter-SemiBold.ttf"),
        ),
    ];
    for (name, bytes) in faces {
        fonts
            .font_data
            .insert(name.to_owned(), Arc::new(FontData::from_static(bytes)));
    }
    egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);
    let fallbacks: Vec<String> = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let with = |first: &str| {
        let mut keys = vec![first.to_owned(), "phosphor".to_owned(), "Hack".to_owned()];
        for key in &fallbacks {
            if !keys.contains(key) {
                keys.push(key.clone());
            }
        }
        keys
    };
    fonts
        .families
        .insert(FontFamily::Proportional, with("inter"));
    fonts.families.insert(
        FontFamily::Name(ICONS.into()),
        vec!["phosphor".to_owned(), "Hack".to_owned()],
    );
    for name in [MEDIUM, SEMIBOLD] {
        fonts
            .families
            .insert(FontFamily::Name(name.into()), with(name));
    }
    fonts
}

/// The style of one theme: egui's own, with Suit's palette, type and spacing.
fn style(dark: bool, p: &Palette) -> egui::Style {
    let mut style = egui::Style {
        visuals: match dark {
            true => egui::Visuals::dark(),
            false => egui::Visuals::light(),
        },
        ..egui::Style::default()
    };
    style.text_styles = [
        (TextStyle::Small, FontId::proportional(11.5)),
        (TextStyle::Body, FontId::proportional(13.5)),
        (TextStyle::Button, FontId::proportional(13.5)),
        (TextStyle::Monospace, FontId::monospace(12.5)),
        (
            TextStyle::Heading,
            FontId::new(17.0, FontFamily::Name(SEMIBOLD.into())),
        ),
    ]
    .into();

    let spacing = &mut style.spacing;
    spacing.item_spacing = vec2(8.0, 4.0);
    spacing.button_padding = vec2(8.0, 3.0);
    spacing.interact_size = vec2(32.0, 22.0);
    spacing.window_margin = Margin::same(16);
    spacing.menu_margin = Margin::same(6);
    spacing.indent = 16.0;
    spacing.icon_width = 15.0;
    spacing.icon_spacing = 6.0;

    let visuals = &mut style.visuals;
    visuals.panel_fill = p.panel;
    visuals.window_fill = p.panel;
    visuals.window_stroke = Stroke::new(1.0, p.border);
    visuals.window_corner_radius = CornerRadius::same(12);
    visuals.menu_corner_radius = CornerRadius::same(10);
    let shade = if dark { 140 } else { 34 };
    visuals.window_shadow = Shadow {
        offset: [0, 8],
        blur: 28,
        spread: 0,
        color: Color32::from_black_alpha(shade),
    };
    visuals.popup_shadow = Shadow {
        offset: [0, 4],
        blur: 16,
        spread: 0,
        color: Color32::from_black_alpha(shade),
    };
    // What is typed into: Suit's own themes have a shade for it, a followed one the
    // side panel's.
    visuals.extreme_bg_color = match (dark, *p == *palette(dark)) {
        (true, true) => Color32::from_rgb(0x15, 0x15, 0x17),
        (false, true) => Color32::WHITE,
        (_, false) => p.side,
    };
    visuals.faint_bg_color = p.side;
    visuals.code_bg_color = p.hover;
    visuals.hyperlink_color = p.accent;
    visuals.warn_fg_color = p.warning;
    visuals.error_fg_color = p.error;
    visuals.selection.bg_fill = p.accent_bg;
    visuals.selection.stroke = Stroke::new(1.0, p.accent_text);
    visuals.text_cursor.stroke = Stroke::new(1.5, p.accent);
    visuals.override_text_color = None;
    visuals.collapsing_header_frame = false;
    visuals.indent_has_left_vline = false;
    visuals.slider_trailing_fill = true;

    // Round at the ends at the height of a button, and still a box round a tall field.
    let radius = CornerRadius::same(11);
    let widgets = &mut visuals.widgets;
    widgets.noninteractive.bg_fill = p.panel;
    widgets.noninteractive.weak_bg_fill = p.panel;
    widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.border);
    widgets.noninteractive.fg_stroke = Stroke::new(1.0, p.text);
    widgets.noninteractive.corner_radius = radius;
    for (state, fill, stroke) in [
        (&mut widgets.inactive, p.hover, p.border),
        (&mut widgets.hovered, p.pressed, p.border_strong),
        (&mut widgets.active, p.pressed, p.border_strong),
        (&mut widgets.open, p.hover, p.border_strong),
    ] {
        state.weak_bg_fill = fill;
        state.bg_fill = fill;
        state.bg_stroke = Stroke::new(1.0, stroke);
        state.fg_stroke = Stroke::new(1.0, p.text);
        state.corner_radius = radius;
        state.expansion = 0.0;
    }
    // A field to type into is the page itself, with a hairline round it.
    widgets.inactive.bg_fill = visuals.extreme_bg_color;
    style
}

/// Which theme the window is drawn in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Choice {
    /// Light or dark as the system is.
    #[default]
    System,
    Light,
    Dark,
}

impl Choice {
    /// The next one, for the button that goes round them.
    pub fn next(self) -> Choice {
        match self {
            Choice::System => Choice::Light,
            Choice::Light => Choice::Dark,
            Choice::Dark => Choice::System,
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Choice::System => icon::CIRCLE_HALF,
            Choice::Light => icon::SUN,
            Choice::Dark => icon::MOON,
        }
    }

    pub fn describe(self) -> &'static str {
        match self {
            Choice::System => "Light or dark as the system is",
            Choice::Light => "Light",
            Choice::Dark => "Dark",
        }
    }

    pub fn apply(self, ctx: &egui::Context) {
        ctx.set_theme(match self {
            Choice::System => ThemePreference::System,
            Choice::Light => ThemePreference::Light,
            Choice::Dark => ThemePreference::Dark,
        });
    }
}

/// Puts Suit's faces and both of its themes into `ctx`.
pub fn install(ctx: &egui::Context) {
    ctx.set_fonts(fonts());
    set_styles(ctx);
}

// ── Pieces of the window ─────────────────────────────────────────────────────

/// An icon, set in Phosphor's own face.
pub fn glyph(icon: &str) -> RichText {
    RichText::new(icon).family(FontFamily::Name(ICONS.into()))
}

/// An icon and words, for a button, a menu or a label.
pub fn with(icon: &str, words: &str) -> (RichText, RichText) {
    (glyph(icon), RichText::new(words))
}

/// An entry of a menu: an icon and words. Its name is its words.
pub fn menu_item(ui: &mut egui::Ui, icon: &str, label: &str) -> Response {
    menu_item_enabled(ui, true, icon, label)
}

pub fn menu_item_enabled(ui: &mut egui::Ui, enabled: bool, icon: &str, label: &str) -> Response {
    let response = ui.add_enabled(enabled, egui::Button::new(with(icon, label)));
    name(&response, enabled, label);
    response
}

/// A menu that opens from a button with an icon and words.
pub fn menu<R>(
    ui: &mut egui::Ui,
    icon: &str,
    label: &str,
    contents: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::InnerResponse<Option<R>> {
    let shown = filled_while_open(ui, |ui| ui.menu_button(with(icon, label), contents));
    name(&shown.response, true, label);
    shown
}

/// Shows the button of a menu, filled for as long as its menu is open.
pub fn filled_while_open<R>(
    ui: &mut egui::Ui,
    button: impl FnOnce(&mut egui::Ui) -> egui::InnerResponse<Option<R>>,
) -> egui::InnerResponse<Option<R>> {
    // Whether it is open is known once it has been shown, so this goes by the last frame.
    let id = ui.next_auto_id().with("open");
    let was_open = ui.data(|data| data.get_temp::<bool>(id).unwrap_or(false));
    let usual = ui.visuals().widgets.clone();
    if was_open {
        // Not the style of what is open in general: egui paints the title bars of windows
        // in that.
        let p = of(ui);
        let mut open = usual.open;
        (open.weak_bg_fill, open.bg_fill) = (p.primary, p.primary);
        open.bg_stroke = Stroke::new(1.0, p.primary);
        open.fg_stroke = Stroke::new(1.0, p.on_primary);
        let widgets = &mut ui.visuals_mut().widgets;
        (widgets.inactive, widgets.hovered, widgets.active) = (open, open, open);
    }
    let shown = button(ui);
    ui.visuals_mut().widgets = usual;
    let is_open = shown.inner.is_some();
    if is_open != was_open {
        ui.data_mut(|data| data.insert_temp(id, is_open));
        ui.ctx().request_repaint();
    }
    shown
}

/// Words in Inter's medium weight.
pub fn medium(text: impl Into<String>) -> RichText {
    RichText::new(text).family(FontFamily::Name(MEDIUM.into()))
}

/// A heading of a panel: what the panel is about.
pub fn heading(ui: &mut egui::Ui, text: &str) {
    ui.label(
        RichText::new(text)
            .size(13.5)
            .family(FontFamily::Name(SEMIBOLD.into()))
            .color(of(ui).text),
    );
}

/// Tells assistive technology and tests what a button that shows an icon is called: its
/// words, not the icon's private codepoint.
pub fn name(response: &Response, enabled: bool, label: &str) {
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, label));
}

/// A tool: an icon and a word, in a quiet pill.
pub fn tool(ui: &mut egui::Ui, glyph: &str, label: &str, hover: &str) -> Response {
    tool_enabled(ui, true, glyph, label, hover)
}

pub fn tool_enabled(
    ui: &mut egui::Ui,
    enabled: bool,
    glyph: &str,
    label: &str,
    hover: &str,
) -> Response {
    let response = ui
        .add_enabled(enabled, egui::Button::new(with(glyph, label)))
        .on_hover_text(hover);
    name(&response, enabled, label);
    response
}

/// A tool with no tooltip of its own yet: the caller adds one.
pub fn tool_plain(ui: &mut egui::Ui, glyph: &str, label: &str) -> Response {
    let response = ui.add(egui::Button::new(with(glyph, label)));
    name(&response, ui.is_enabled(), label);
    response
}

/// A button that shows only an icon; what it does is in its tooltip, and its name.
pub fn icon_button(ui: &mut egui::Ui, glyph: &str, label: &str) -> Response {
    icon_button_enabled(ui, true, glyph, label)
}

pub fn icon_button_enabled(ui: &mut egui::Ui, enabled: bool, glyph: &str, label: &str) -> Response {
    let button = egui::Button::new(self::glyph(glyph).size(17.0)).frame(false);
    let response = ui.add_enabled(enabled, button).on_hover_text(label);
    name(&response, enabled, label);
    response
}

/// The one strongest button of a view: filled, and rounded at the ends.
pub fn primary(ui: &mut egui::Ui, glyph: &str, label: &str, hover: &str) -> Response {
    let p = of(ui);
    let text = (
        self::glyph(glyph).color(p.on_primary),
        RichText::new(label)
            .color(p.on_primary)
            .family(FontFamily::Name(MEDIUM.into())),
    );
    let button = egui::Button::new(text)
        .fill(p.primary)
        .stroke(Stroke::NONE)
        .corner_radius(CornerRadius::same(14))
        .min_size(vec2(0.0, 28.0));
    let response = ui.add(button).on_hover_text(hover);
    name(&response, true, label);
    response
}

/// A tab of the row that says what the window is for: a pill, filled when chosen.
pub fn tab(ui: &mut egui::Ui, label: &str, chosen: bool) -> Response {
    let p = of(ui);
    let button = match chosen {
        true => egui::Button::new(medium(label).color(p.on_primary))
            .fill(p.primary)
            .stroke(Stroke::NONE),
        false => egui::Button::new(RichText::new(label).color(p.weak)),
    };
    let response = ui.add(
        button
            .corner_radius(CornerRadius::same(13))
            .min_size(vec2(0.0, 26.0)),
    );
    response
        .widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Button, true, chosen, label));
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A field-shaped button with a magnifying glass, which opens the command search.
pub fn search_pill(ui: &mut egui::Ui, width: f32, hint: &str, keys: &str) -> Response {
    let p = of(ui);
    let (rect, response) = ui.allocate_exact_size(vec2(width, 28.0), Sense::click());
    let fill = match response.hovered() {
        true => p.hover,
        false => ui.visuals().extreme_bg_color,
    };
    ui.painter().rect(
        rect,
        CornerRadius::same(14),
        fill,
        Stroke::new(1.0, p.border_strong),
        StrokeKind::Inside,
    );
    ui.painter().text(
        rect.left_center() + vec2(12.0, 0.0),
        egui::Align2::LEFT_CENTER,
        icon::MAGNIFYING_GLASS,
        FontId::new(15.0, FontFamily::Name(ICONS.into())),
        p.weak,
    );
    ui.painter().text(
        rect.left_center() + vec2(34.0, 0.0),
        egui::Align2::LEFT_CENTER,
        hint,
        FontId::proportional(13.0),
        p.weak,
    );
    ui.painter().text(
        rect.right_center() - vec2(12.0, 0.0),
        egui::Align2::RIGHT_CENTER,
        keys,
        FontId::proportional(11.5),
        p.weak,
    );
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Find tools and commands")
    });
    response.on_hover_cursor(egui::CursorIcon::Text)
}

/// A small rounded count or mark, in a colour of its own.
pub fn badge(ui: &mut egui::Ui, text: &str, fill: Color32, words: Color32) -> Response {
    let galley = ui.painter().layout_no_wrap(
        text.to_owned(),
        FontId::new(11.5, FontFamily::Name(MEDIUM.into())),
        words,
    );
    let size = galley.size() + vec2(12.0, 4.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(9), fill);
    ui.painter()
        .galley(rect.center() - galley.size() / 2.0, galley, words);
    response
}

/// A frame for a group of things on a panel: a card with a hairline round it.
pub fn card(ui: &egui::Ui) -> egui::Frame {
    let p = of(ui);
    egui::Frame::new()
        .fill(p.card)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(10))
}

/// The space around something placed on a panel.
pub fn panel_margin() -> Margin {
    Margin::symmetric(12, 10)
}

/// The size of an icon in a row of tools.
pub const TOOL_ICON: Vec2 = vec2(17.0, 17.0);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_on_a_slide_can_be_read_on_any_background() {
        for shade in 0..=255 {
            for background in [[shade; 3], [shade, 0, 64], [32, shade, 255]] {
                let [r, g, b] = background;
                let behind = Rgba([r, g, b, 255]);
                for words in [ON_SLIDE_WORDS, ON_SLIDE_PICKED] {
                    let shown = on_slide(words, behind);
                    let contrast = contrast(shown, opaque(behind));
                    assert!(contrast >= 4.5, "{contrast} on {background:?}");
                }
            }
        }
        // Where they can be read as they are, they stay so.
        assert_eq!(on_slide(ON_SLIDE_WORDS, Rgba::BLACK), ON_SLIDE_WORDS);
        // The reminders in the corners go the other way from the slide.
        assert!(faint_on(Rgba::BLACK).r() > 0);
        assert_eq!(faint_on(Rgba::WHITE).r(), 0);
    }
}
