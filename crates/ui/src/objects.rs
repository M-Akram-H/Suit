//! Naming an object: typed in, or chosen from a menu of the objects there are and of what
//! they are made of. Whatever a deck can name can be named here, `f[1][2]` as well as `f`.

use eframe::egui::{self, IntoAtoms, RichText, containers::menu};
use suit_check::{NoPart, ObjectState, State};
use suit_core::{Arg, Command, Expr, Object, Place, Presence, SlideContent, Sym, VarId};
use suit_render::Part;

use crate::{
    editors::Scope,
    style,
    theme::{self, icon},
};

/// What a field wants named.
#[derive(Clone, Copy)]
struct Wanted<'a> {
    kind: &'a Sym,
    /// Only objects as they were made, not their parts: what can go into a group.
    whole: bool,
}

impl Scope<'_> {
    fn object(&self, var: VarId) -> Option<&ObjectState> {
        self.objects.iter().find(|object| object.var == var)
    }

    /// The kind and presence of what a place names, as far as that is known here.
    fn part(&self, place: &Place) -> Option<(Sym, State)> {
        self.object(place.root)?.part(self.sig, &place.path).ok()
    }

    /// The kind of the object a place names, as far as it is known here.
    pub fn kind_of(&self, place: &Place) -> Option<Sym> {
        self.part(place).map(|(kind, _)| kind)
    }

    /// Says why there is no such part, if the object exists and has none there. The number
    /// of parts is known of a group, and of anything else once Manim has made it.
    fn no_such_part(&self, place: &Place) -> Option<String> {
        let object = self.object(place.root)?;
        let written = |depth: usize| {
            self.pretty().place(&Place {
                root: place.root,
                path: place.path[..depth].to_vec(),
            })
        };
        let only = |depth: usize, parts: usize| {
            let whole = written(depth);
            match parts {
                0 => format!("{whole} has no parts."),
                1 => format!("{whole} has only one part, {whole}[0]."),
                parts => format!(
                    "{whole} has only {parts} parts, {whole}[0] to {whole}[{}].",
                    parts - 1
                ),
            }
        };
        match object.part(self.sig, &place.path) {
            Err(NoPart::Morphed) => {
                return Some(format!(
                    "{} was turned into another shape, and has no parts of its own any more.",
                    written(0)
                ));
            }
            Err(NoPart::Few { depth, parts }) => return Some(only(depth, parts)),
            Ok(_) => {}
        }
        let made = self.made.get(&place.root)?;
        let depth = made.at(&place.path).err()?;
        let parts = made.at(&place.path[..depth]).map_or(0, |at| at.parts.len());
        Some(only(depth, parts))
    }

    /// The same for the first object in a formula that has no such part.
    pub fn no_such_part_in(&self, expr: &Expr) -> Option<String> {
        match expr {
            Expr::Place(place) => self.no_such_part(place),
            Expr::Query { target, args, .. } => self.no_such_part(target).or_else(|| {
                args.iter().find_map(|(_, arg)| match arg {
                    Arg::Expr(expr) => self.no_such_part_in(expr),
                    _ => None,
                })
            }),
            Expr::Vec3(parts) => parts.iter().find_map(|part| self.no_such_part_in(part)),
            Expr::Call { args, .. } => args.iter().find_map(|arg| self.no_such_part_in(arg)),
            Expr::If {
                cond,
                then,
                otherwise,
            } => [cond, then, otherwise]
                .into_iter()
                .find_map(|part| self.no_such_part_in(part)),
            _ => None,
        }
    }

    /// Reads the name of an object as it was typed, or says why it names none that can
    /// stand here. Of several objects with one name it is `current`, else the newest.
    fn read_object(
        &self,
        text: &str,
        wanted: Wanted,
        current: Option<VarId>,
    ) -> Result<Place, String> {
        let text = text.trim();
        if text.is_empty() {
            return Err("Write the name of an object, or choose one with the arrow.".to_owned());
        }
        let called = |var: &VarId, name: &str| self.deck.names.get(var).is_some_and(|n| n == name);
        let find = |name: &str| {
            let named = self.objects.iter().rev().map(|object| object.var);
            let mut named = named.filter(|var| called(var, name));
            current.filter(|var| called(var, name)).or(named.next())
        };
        // The whole of it may be a name, brackets and all; else a name and part numbers.
        let place = match find(text) {
            Some(var) => Place::var(var),
            None => {
                let (name, path) = numbered(text)?;
                let bare = name
                    .strip_prefix('`')
                    .and_then(|name| name.strip_suffix('`'))
                    .unwrap_or(name);
                match find(bare) {
                    Some(root) => Place { root, path },
                    None => return Err(self.no_such_object(bare)),
                }
            }
        };
        if wanted.whole && !place.path.is_empty() {
            return Err("Only a whole object can go here, not a part of one.".to_owned());
        }
        if let Some(problem) = self.no_such_part(&place) {
            return Err(problem);
        }
        match self.kind_of(&place) {
            Some(kind) if !self.sig.is_subkind(&kind, wanted.kind) => Err(format!(
                "This has to be a {}, and {} is a {kind}.",
                wanted.kind,
                self.pretty().place(&place)
            )),
            _ => Ok(place),
        }
    }

    /// Why nothing here is called `name`, and what may have been meant.
    fn no_such_object(&self, name: &str) -> String {
        let called = |var: &VarId| self.deck.names.get(var).map(String::as_str);
        if self.values.iter().any(|var| called(var) == Some(name)) {
            return format!("“{name}” is a value, not an object.");
        }
        let steps = self
            .deck
            .slides
            .iter()
            .filter_map(|slide| match &slide.content {
                SlideContent::Blueprint(blueprint) => Some(&blueprint.body),
                SlideContent::Media { .. } => None,
            });
        let later = steps.flatten().any(|node| {
            matches!(&node.item, Command::LetObject { var, .. } if called(var) == Some(name))
        });
        if later {
            return format!("“{name}” is not made until later, so it cannot be used here yet.");
        }
        let alike = self.objects.iter().rev().find_map(|object| {
            let other = called(&object.var)?;
            (other.to_lowercase() == name.to_lowercase()).then_some(other)
        });
        match alike {
            Some(other) => {
                format!("There is no object called “{name}” here. Did you mean “{other}”?")
            }
            None => format!("There is no object called “{name}” here."),
        }
    }

    /// The objects that are in a group, and so cannot go into another.
    fn grouped(&self) -> Vec<VarId> {
        fn members(object: &Object) -> &[Place] {
            match object {
                Object::Group { items, .. } => items,
                Object::Chain { base, .. } => members(&base.item),
                _ => &[],
            }
        }
        let mut grouped = Vec::new();
        for slide in &self.deck.slides {
            if let SlideContent::Blueprint(blueprint) = &slide.content {
                for node in &blueprint.body {
                    if let Command::LetObject { value, .. } = &node.item {
                        grouped.extend(members(&value.item).iter().map(|place| place.root));
                    }
                }
            }
        }
        grouped
    }

    /// The newest object that is in no group yet: one that a group could still take in.
    pub fn free_to_group(&self) -> Option<VarId> {
        let grouped = self.grouped();
        let mut newest = self.objects.iter().rev().map(|object| object.var);
        newest.find(|var| !grouped.contains(var))
    }
}

/// Parts a text such as `f[1][2]` into the name and the numbers behind it.
fn numbered(text: &str) -> Result<(&str, Vec<u32>), String> {
    let mut name = text;
    let mut path = Vec::new();
    while let Some(rest) = name.strip_suffix(']') {
        let Some((before, number)) = rest.rsplit_once('[') else {
            return Err(format!("“{text}” has a ] without its [."));
        };
        let number = number
            .trim()
            .parse()
            .map_err(|_| "A part is picked by its number, and the first is [0].".to_owned())?;
        path.insert(0, number);
        name = before.trim_end();
    }
    match name.contains('[') && !name.ends_with('`') {
        true => Err("The number of a part stands between [ and ], as in [0].".to_owned()),
        false => Ok((name, path)),
    }
}

/// What is said of an object, after its name, about being on the slide.
pub fn presence(state: State) -> &'static str {
    match state {
        State::Is(Presence::On) => "",
        State::Is(Presence::Off) => "  (not on the slide)",
        State::Is(Presence::Spent) => "  (used up)",
        State::Mixed => "  (partly on the slide)",
    }
}

/// Names one of the objects that exist here and are of `kind`, or a part of one.
pub fn object(ui: &mut egui::Ui, scope: &Scope, kind: &Sym, expr: &mut Expr) -> bool {
    let wanted = Wanted { kind, whole: false };
    choose(ui, scope, wanted, expr)
}

/// Where an object is made on the spot: a menu for having one of those that exist instead.
pub fn instead(ui: &mut egui::Ui, scope: &Scope, kind: &Sym) -> Option<Place> {
    let wanted = Wanted { kind, whole: false };
    let menu = ui.menu_button("Use an object there is", |ui| list(ui, scope, wanted, None));
    menu.inner.flatten()
}

/// Names an object, and not a part of one.
pub fn place(ui: &mut egui::Ui, scope: &Scope, kind: &Sym, whole: bool, place: &mut Place) -> bool {
    let mut expr = Expr::Place(place.clone());
    let wanted = Wanted { kind, whole };
    let changed = choose(ui, scope, wanted, &mut expr);
    if let Expr::Place(chosen) = expr
        && changed
    {
        *place = chosen;
    }
    changed
}

/// What is being typed into a field, or was, and does not name anything.
#[derive(Clone)]
struct Typed {
    text: String,
    problem: Option<String>,
    /// What the field stood for before any of it was typed.
    before: Expr,
    /// What it stood for afterwards, and the last frame it was drawn in: once either is
    /// past, so is what was typed.
    over: Expr,
    frame: u64,
}

/// The width of the button that opens the menu.
const ARROW: f32 = 28.0;

/// A field with the name of an object, which can be typed over, and a button that lists
/// what there is. What is typed is taken as soon as it names something that fits. While it
/// does not, the field says what is wrong, also once it is left, and stands for what it
/// did before: not for a name that was passed on the way, as `f` is on the way to `f[7]`.
fn choose(ui: &mut egui::Ui, scope: &Scope, wanted: Wanted, expr: &mut Expr) -> bool {
    let current = match &*expr {
        Expr::Place(place) => Some(place.clone()),
        Expr::Var(var) => Some(Place::var(*var)),
        _ => None,
    };
    let written = current
        .as_ref()
        .map_or_else(String::new, |place| scope.pretty().place(place));
    let id = ui.id().with("object");
    let field = id.with("field");
    let frame = ui.ctx().cumulative_frame_nr();
    let typing = ui.memory(|memory| memory.has_focus(field));
    let mut typed = ui
        .data(|data| data.get_temp::<Typed>(id))
        .filter(|kept| kept.frame + 1 >= frame && kept.over == *expr)
        .filter(|kept| typing || kept.problem.is_some())
        .unwrap_or_else(|| Typed {
            text: written.clone(),
            problem: None,
            before: expr.clone(),
            over: expr.clone(),
            frame,
        });
    let mut next = None;
    let width = ui.spacing().combo_width;
    ui.vertical(|ui| {
        ui.set_max_width(width);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            let wrong = typed.problem.is_some().then_some(style::ERROR);
            let edit = egui::TextEdit::singleline(&mut typed.text)
                .id(field)
                .hint_text("choose…")
                .text_color_opt(wrong)
                .desired_width(width - ARROW - 2.0);
            let response = ui.add(edit).on_hover_text(
                "The name of an object. A part of it is picked by its number, and the first \
                 is 0: f[0], f[1][2].",
            );
            // Also while it is only being looked at: Manim may have made the object since.
            if response.changed() || (typing && typed.problem.is_some()) {
                let root = current.as_ref().map(|place| place.root);
                match scope.read_object(&typed.text, wanted, root) {
                    Ok(place) => {
                        typed.problem = None;
                        next = Some(Expr::Place(place));
                    }
                    Err(problem) => {
                        typed.problem = Some(problem);
                        next = Some(typed.before.clone());
                    }
                }
            }
            let arrow = theme::glyph(icon::CARET_DOWN).size(12.0);
            let arrow = egui::Button::new(arrow).min_size(egui::vec2(ARROW, 0.0));
            let (button, picked) = menu::MenuButton::from_button(arrow)
                .ui(ui, |ui| list(ui, scope, wanted, current.as_ref()));
            let button = button.on_hover_text("Choose from the objects there are here");
            style::as_button(&button, false, "Choose an object");
            if let Some(place) = picked.and_then(|picked| picked.inner) {
                typed.text = scope.pretty().place(&place);
                typed.problem = None;
                next = Some(Expr::Place(place));
            }
        });
        if let Some(problem) = &typed.problem {
            ui.colored_label(style::ERROR, problem);
            if !typing && !written.is_empty() {
                ui.weak(format!("Until then this stays {written}."));
            }
        } else if let Some(problem) = current
            .as_ref()
            .filter(|_| next.is_none())
            .and_then(|place| scope.no_such_part(place))
        {
            // It was there when it was named, and is not since the object was changed.
            ui.colored_label(style::ERROR, problem);
        }
    });
    let next = next.filter(|next| next != expr);
    let changed = next.is_some();
    if let Some(next) = next {
        *expr = next;
    }
    (typed.over, typed.frame) = (expr.clone(), frame);
    ui.data_mut(|data| data.insert_temp(id, typed));
    changed
}

/// The menu of the objects that fit, each with a menu of its parts. Returns the one that
/// was clicked.
fn list(
    ui: &mut egui::Ui,
    scope: &Scope,
    wanted: Wanted,
    current: Option<&Place>,
) -> Option<Place> {
    let taken = match wanted.whole {
        true => scope.grouped(),
        false => Vec::new(),
    };
    let mut chosen = None;
    let mut any = false;
    egui::ScrollArea::vertical()
        .max_height(LIST)
        .show(ui, |ui| {
            for object in scope.objects {
                let place = Place::var(object.var);
                if taken.contains(&object.var) && current != Some(&place) {
                    continue;
                }
                let made = scope.made.get(&object.var).map(|made| &**made);
                any |= row(ui, scope, wanted, current, &place, made, &mut chosen);
            }
        });
    if !any {
        ui.weak(format!("There is no {} here yet.", wanted.kind));
    }
    chosen
}

/// How tall a menu may be before it is scrolled.
const LIST: f32 = 320.0;

/// The parts of the object at `place` that are parts of it and not the object itself, by
/// their numbers, with what Manim made of each.
fn parts<'p>(scope: &Scope, place: &Place, made: Option<&'p Part>) -> Vec<(u32, Option<&'p Part>)> {
    match made {
        Some(made) => (0..)
            .zip(&made.parts)
            .filter_map(|(index, part)| Some((index, Some(part.as_ref()?))))
            .collect(),
        // Before Manim has made it, at least the members of a group are known.
        None => {
            let object = scope.object(place.root);
            let known = object.and_then(|object| object.parts(scope.sig, &place.path));
            let count = known.unwrap_or(0) as u32;
            (0..count).map(|index| (index, None)).collect()
        }
    }
}

/// Whether the object at `place` fits, or some part of it does.
fn offers(scope: &Scope, wanted: Wanted, place: &Place, made: Option<&Part>) -> bool {
    let Some(kind) = scope.kind_of(place) else {
        return false;
    };
    scope.sig.is_subkind(&kind, wanted.kind)
        || (!wanted.whole
            && parts(scope, place, made)
                .into_iter()
                .any(|(index, part)| offers(scope, wanted, &place.child(index), part)))
}

/// One line of the menu, for the object at `place` and, in a menu beside it, for its parts.
/// Returns whether there was anything to show.
fn row(
    ui: &mut egui::Ui,
    scope: &Scope,
    wanted: Wanted,
    current: Option<&Place>,
    place: &Place,
    made: Option<&Part>,
    chosen: &mut Option<Place>,
) -> bool {
    let Some((kind, state)) = scope.part(place) else {
        return false;
    };
    let fits = scope.sig.is_subkind(&kind, wanted.kind);
    let mut parts = match wanted.whole {
        true => Vec::new(),
        false => parts(scope, place, made),
    };
    parts.retain(|(index, part)| offers(scope, wanted, &place.child(*index), *part));
    if !fits && parts.is_empty() {
        return false;
    }
    let name = scope.pretty().place(place);
    // A name says what the object is; a number does not.
    let says = match made {
        Some(made) if !place.path.is_empty() => made.label.as_str(),
        _ => "",
    };
    let about = [says, presence(state).trim_start()].join("  ");
    let about = about.trim();
    let mut line = RichText::new(&name).into_atoms();
    if !about.is_empty() {
        line.push_right(RichText::new(about).weak());
    }
    let here = current == Some(place);
    let response = if parts.is_empty() {
        let button = egui::Button::selectable(here, line);
        let response = ui.add(button);
        if response.clicked() {
            *chosen = Some(place.clone());
            ui.close();
        }
        response
    } else {
        let inside = here || current.is_some_and(|current| place.contains(current));
        let button = egui::Button::selectable(inside, line)
            .right_text(theme::glyph(icon::CARET_RIGHT).size(12.0));
        let (response, _) = menu::SubMenuButton::from_button(button).ui(ui, |ui| {
            egui::ScrollArea::vertical()
                .max_height(LIST)
                .show(ui, |ui| {
                    if fits {
                        let whole = egui::Button::selectable(here, format!("all of {name}"));
                        let response = ui.add(whole);
                        if response.clicked() {
                            *chosen = Some(place.clone());
                            ui.close();
                        }
                        point_at(ui, &response, place);
                        ui.separator();
                    }
                    for (index, part) in parts {
                        let part_of = place.child(index);
                        row(ui, scope, wanted, current, &part_of, part, chosen);
                    }
                });
        });
        // A click on the name means the whole; from the keyboard it opens the parts.
        if fits && response.clicked_by(egui::PointerButton::Primary) {
            *chosen = Some(place.clone());
            ui.close();
        }
        response
    };
    style::as_button(&response, here, format!("{name} {about}").trim());
    point_at(ui, &response, place);
    true
}

/// Under this name in the window's memory: what the pointer is on in a menu of objects.
const POINTED: &str = "object pointed at";

/// Has the canvas show which object a line of the menu is about, while the pointer is on it.
fn point_at(ui: &egui::Ui, response: &egui::Response, place: &Place) {
    if response.hovered() {
        let now = (place.clone(), ui.ctx().cumulative_frame_nr());
        ui.data_mut(|data| data.insert_temp(egui::Id::new(POINTED), now));
    }
}

/// The object the pointer is on in a menu, for the canvas to show.
pub fn pointed_at(ctx: &egui::Context) -> Option<Place> {
    let (place, at) = ctx.data(|data| data.get_temp::<(Place, u64)>(egui::Id::new(POINTED)))?;
    (at + 1 >= ctx.cumulative_frame_nr()).then_some(place)
}

#[cfg(test)]
mod tests {
    use std::{collections::BTreeMap, path::Path, sync::Arc};

    use serde_json::Value;
    use suit_core::{Anim, Command};
    use suit_engine::{Session, library::Library};
    use suit_render::{Prober, Sidecar, Watch};

    use super::*;

    const ANY: &str = suit_sig::ROOT_KIND;

    fn wanted(kind: &Sym) -> Wanted<'_> {
        Wanted { kind, whole: false }
    }

    fn leaf(label: &str) -> Option<Part> {
        Some(Part {
            label: label.to_owned(),
            parts: Vec::new(),
        })
    }

    fn made(label: &str, parts: Vec<Option<Part>>) -> Option<Part> {
        Some(Part {
            label: label.to_owned(),
            parts,
        })
    }

    /// The piece of the library with a mapping `f`, two formulas and a name, as Manim makes
    /// the mapping: two sets of an oval and its elements, and the arrows.
    fn mapping() -> (Session, BTreeMap<VarId, Arc<Part>>) {
        let library = Library::builtin();
        let mut items = library.items.iter();
        let item = items.find(|item| item.name == "A function as a mapping");
        let session = Session::from_template(&item.unwrap().deck);
        let set = |names: &[&str]| {
            let mut parts = vec![leaf("Ellipse")];
            parts.extend(names.iter().map(|name| made(name, vec![leaf(name)])));
            made("a set", parts)
        };
        let arrow = || made("Arrow", vec![None, leaf("the tip")]);
        let arrows = made("4 × Arrow", (0..4).map(|_| arrow()).collect());
        let sets = vec![
            set(&["“1”", "“2”", "“3”", "“4”"]),
            set(&["“a”", "“b”", "“c”"]),
            arrows,
        ];
        let f = session.checked.slides[0].exit[0].var;
        let whole = made("Mapping", sets).unwrap();
        (session, BTreeMap::from([(f, Arc::new(whole))]))
    }

    fn scope<'a>(
        session: &'a Session,
        slide: usize,
        step: usize,
        parts: BTreeMap<VarId, Arc<Part>>,
    ) -> Scope<'a> {
        Scope::new(
            &session.sig,
            &session.deck,
            session.objects_before_step(slide, Some(step)),
            session.values_before_step(slide, Some(step)),
        )
        .knowing(&[], parts)
    }

    /// Everything the menu lists, at whatever depth.
    fn listed(scope: &Scope, wanted: Wanted) -> Vec<Place> {
        fn add(
            scope: &Scope,
            wanted: Wanted,
            place: &Place,
            made: Option<&Part>,
            out: &mut Vec<Place>,
        ) {
            if !offers(scope, wanted, place, made) {
                return;
            }
            let kind = scope.kind_of(place).unwrap();
            if scope.sig.is_subkind(&kind, wanted.kind) {
                out.push(place.clone());
            }
            for (index, part) in parts(scope, place, made) {
                add(scope, wanted, &place.child(index), part, out);
            }
        }
        let mut out = Vec::new();
        for object in scope.objects {
            let made = scope.made.get(&object.var).map(|made| &**made);
            add(scope, wanted, &Place::var(object.var), made, &mut out);
        }
        out
    }

    #[test]
    fn a_name_and_part_numbers_are_told_apart() {
        assert_eq!(numbered("f"), Ok(("f", vec![])));
        assert_eq!(numbered("f[1][2]"), Ok(("f", vec![1, 2])));
        assert_eq!(numbered("dot 2 [ 10 ]"), Ok(("dot 2", vec![10])));
        assert_eq!(numbered("`a [b`[3]"), Ok(("`a [b`", vec![3])));
        for wrong in ["f[1", "f1]", "f[x]", "f[-1]", "f[]", "f[1]2["] {
            assert!(numbered(wrong).is_err(), "{wrong}");
        }
    }

    #[test]
    fn what_is_typed_names_an_object_or_says_why_not() {
        let (session, parts) = mapping();
        let last = session.steps_of(0).len() - 1;
        let any = Sym::from(ANY);
        let here = scope(&session, 0, last, parts.clone());
        let read = |text: &str| {
            let place = here.read_object(text, wanted(&any), None)?;
            Ok::<_, String>(here.pretty().place(&place))
        };
        for good in [
            "f",
            "A",
            "name",
            "f[1]",
            "f[1][1]",
            " f[1][2] ",
            "f[2][3][1]",
        ] {
            assert_eq!(read(good), Ok(good.trim().to_owned()));
        }
        // An arrow counts as its own first part, as it does in Python.
        assert_eq!(read("f[2][0][0]"), Ok("f[2][0][0]".to_owned()));
        for (wrong, why) in [
            ("", "Write the name of an object"),
            ("g", "There is no object called “g” here."),
            ("F", "Did you mean “f”?"),
            ("f[3]", "f has only 3 parts, f[0] to f[2]."),
            ("f[1][4]", "f[1] has only 4 parts, f[1][0] to f[1][3]."),
            ("f[1][2][1]", "f[1][2] has only one part, f[1][2][0]."),
            ("f[1][0][0]", "f[1][0] has no parts."),
            ("f[one]", "picked by its number"),
            ("f[1", "stands between [ and ]"),
        ] {
            let said = read(wrong).unwrap_err();
            assert!(said.contains(why), "{wrong}: {said}");
        }
        // A field that wants a formula takes no arrow, and the last object made is not
        // there yet where the first step is.
        let formula = Sym::from("MathTex");
        let said = here.read_object("f[2]", wanted(&formula), None);
        assert!(said.unwrap_err().contains("has to be a MathTex"));
        let early = scope(&session, 0, 1, parts);
        let said = early.read_object("name", wanted(&any), None);
        assert!(said.unwrap_err().contains("not made until later"));
        let whole = Wanted {
            whole: true,
            ..wanted(&any)
        };
        assert!(here.read_object("f[1]", whole, None).is_err());
    }

    #[test]
    fn the_menu_goes_down_to_every_part() {
        let (session, parts) = mapping();
        let last = session.steps_of(0).len() - 1;
        let any = Sym::from(ANY);
        let here = scope(&session, 0, last, parts);
        let names: Vec<String> = listed(&here, wanted(&any))
            .iter()
            .map(|place| here.pretty().place(place))
            .collect();
        for name in [
            "f",
            "f[0]",
            "f[1][1]",
            "f[1][2]",
            "f[2][3]",
            "f[2][3][1]",
            "A",
        ] {
            assert!(names.contains(&name.to_owned()), "{name} is on the menu");
        }
        // The arrow under its own first number would only be the arrow again.
        assert!(!names.contains(&"f[2][3][0]".to_owned()));
        // Of a kind that no part has, only the objects of that kind.
        let formula = Sym::from("MathTex");
        assert_eq!(listed(&here, wanted(&formula)).len(), 3);
    }

    #[test]
    fn a_group_has_its_members_before_manim_has_made_it() {
        let mut session = Session::blank();
        let vars: Vec<VarId> = ["Circle", "Square"]
            .into_iter()
            .map(|ctor| session.add_object(ctor).unwrap())
            .collect();
        let group = session.add_group(&vars).unwrap();
        let end = session.steps_of(0).len();
        let here = scope(&session, 0, end, BTreeMap::new());
        let square = Sym::from("Square");
        let kind = here.kind_of(&Place::var(group).child(1)).unwrap();
        assert_eq!(kind, square);
        let offered = listed(&here, wanted(&square));
        assert_eq!(offered, [Place::var(vars[1]), Place::var(group).child(1)]);
        let place = Place::var(group).child(2);
        let said = here.no_such_part(&place).unwrap();
        assert!(said.contains("only 2 parts"), "{said}");
        assert_eq!(here.free_to_group(), Some(group));
    }

    /// Every place a step names, however deep in it.
    fn named(value: &Value, out: &mut Vec<Place>) {
        match value {
            Value::Object(fields) => {
                if fields.contains_key("root") {
                    out.push(serde_json::from_value(value.clone()).unwrap());
                }
                fields.values().for_each(|field| named(field, out));
            }
            Value::Array(items) => items.iter().for_each(|item| named(item, out)),
            _ => {}
        }
    }

    /// Every method a step calls, with what it is called on.
    fn called(command: &Command) -> Vec<(&Place, &Sym)> {
        fn in_anim<'a>(anim: &'a Anim, out: &mut Vec<(&'a Place, &'a Sym)>) {
            match anim {
                Anim::Prim { .. } => {}
                Anim::Animate { target, calls, .. } => {
                    out.extend(calls.iter().map(|call| (target, &call.method)));
                }
                Anim::Par { items, .. } | Anim::Seq { items, .. } => {
                    items.iter().for_each(|item| in_anim(&item.item, out));
                }
            }
        }
        let mut out = Vec::new();
        match command {
            Command::Apply { target, call } => out.push((target, &call.method)),
            Command::Attach { target, updater } => out.push((target, &updater.call().method)),
            Command::Play { anims } => anims.iter().for_each(|anim| in_anim(&anim.item, &mut out)),
            _ => {}
        }
        out
    }

    /// What a deck of Suit's own names can be named in the window: typed, and found in the
    /// menu. Otherwise whoever changed it could not change it back. Likewise what it has an
    /// object do is among what the window offers for that object.
    #[test]
    #[ignore = "needs Manim"]
    fn whatever_the_library_names_can_be_typed_and_chosen() {
        let mut decks: Vec<(String, Session)> = Library::builtin()
            .items
            .iter()
            .map(|item| (item.name.clone(), Session::from_template(&item.deck)))
            .collect();
        decks.push(("the sample".to_owned(), Session::sample()));
        let mut prober = Prober::new(Sidecar::locate(Path::new(env!("CARGO_MANIFEST_DIR"))));
        let any = Sym::from(ANY);
        let mut parts_named = 0;
        for (name, mut session) in decks {
            let (deck, sig, checked) = (&session.deck, &session.sig, &session.checked);
            let shown = prober.probe(deck, sig, checked, Watch::patient()).unwrap();
            assert_eq!(shown.error, None, "{name}");
            session.snapshots = shown;
            for slide in 0..session.deck.slides.len() {
                for (step, node) in session.steps_of(slide).iter().enumerate() {
                    let parts = session.parts_before_step(slide, Some(step));
                    let here = scope(&session, slide, step, parts);
                    let mut places = Vec::new();
                    named(&serde_json::to_value(&node.item).unwrap(), &mut places);
                    let offered = listed(&here, wanted(&any));
                    for (target, method) in called(&node.item) {
                        let kind = here.kind_of(target).unwrap();
                        let known = here.sig.methods_of(&kind).any(|(name, _)| name == method);
                        assert!(known, "a {kind} can do {method} in {name}");
                    }
                    for place in places {
                        // What the step itself makes is there once it has.
                        if matches!(&node.item, Command::LetObject { var, .. } if *var == place.root)
                        {
                            continue;
                        }
                        let written = here.pretty().place(&place);
                        let read = here.read_object(&written, wanted(&any), Some(place.root));
                        let at = format!("{name}, slide {}, step {}", slide + 1, step + 1);
                        assert_eq!(read.as_ref(), Ok(&place), "{written} in {at}");
                        assert!(offered.contains(&place), "{written} on the menu in {at}");
                        parts_named += usize::from(!place.path.is_empty());
                        if let Some(Ok(part)) =
                            here.made.get(&place.root).map(|made| made.at(&place.path))
                            && !place.path.is_empty()
                        {
                            println!("{at}: {written} {}", part.label);
                        }
                    }
                }
            }
        }
        assert!(parts_named >= 25, "only {parts_named} parts are named");
    }
}
