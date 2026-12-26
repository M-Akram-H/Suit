//! Editors for the arguments of constructors, methods and animations: one widget per type
//! of the catalogue (spec §5.1). Each returns whether it changed what it was given.

use std::{collections::BTreeMap, sync::Arc};

use eframe::egui::{self, Align, Color32, Layout, RichText};
use suit_check::ObjectState;
use suit_codegen::{
    formula::{self, Names},
    pretty::Pretty,
};
use suit_core::{Arg, Args, Deck, Expr, Place, Rgba, Sym, UNBOUND, VarId};
use suit_engine::stretches;
use suit_render::{Part, Remark};
use suit_sig::{AnimParam, AnimParamType, Base, Constant, Param, Pass, Signature, Type};

use crate::{
    objects::{instead, object},
    properties::edit_object,
    style,
};

/// The type of words.
const STR: Type = Type::Base(Base::Str);

/// What an editor may refer to: the catalogue, and the objects and values that exist at
/// this point.
#[derive(Clone)]
pub struct Scope<'a> {
    pub sig: &'a Signature,
    pub deck: &'a Deck,
    pub objects: &'a [ObjectState],
    /// The same objects, as formulas name them.
    named: Vec<VarId>,
    /// The values a formula may read here: the named ones, then the parameters of whatever
    /// is being edited.
    pub(crate) values: Vec<VarId>,
    /// What the objects are made of, as far as Manim has made them.
    pub(crate) made: BTreeMap<VarId, Arc<Part>>,
    /// What Manim remarked on when it last ran the deck: what graphs found, for one.
    remarks: &'a [Remark],
}

impl<'a> Scope<'a> {
    pub fn new(
        sig: &'a Signature,
        deck: &'a Deck,
        objects: &'a [ObjectState],
        values: Vec<VarId>,
    ) -> Scope<'a> {
        Scope {
            sig,
            deck,
            objects,
            named: objects.iter().map(|object| object.var).collect(),
            values,
            made: BTreeMap::new(),
            remarks: &[],
        }
    }

    /// The same, knowing what Manim remarked on and what it made the objects of.
    pub fn knowing(mut self, remarks: &'a [Remark], made: BTreeMap<VarId, Arc<Part>>) -> Scope<'a> {
        (self.remarks, self.made) = (remarks, made);
        self
    }

    /// What the graph `var` found out about its rule, if Manim has made it.
    fn found_by(&self, var: VarId) -> Option<&'a Remark> {
        let remarks = self.remarks.iter().rev();
        remarks
            .into_iter()
            .find(|remark| remark.var == var && remark.what == "plot")
    }

    /// The same, inside something that has `parameter`: a function, or a step that is
    /// repeated with the time passed.
    pub fn inside(&self, parameter: VarId) -> Scope<'a> {
        let mut scope = self.clone();
        scope.values.push(parameter);
        scope
    }

    fn names(&self) -> Names<'_> {
        Names {
            deck: self.deck,
            sig: self.sig,
            objects: &self.named,
            values: &self.values,
        }
    }

    pub fn pretty(&self) -> Pretty<'_> {
        Pretty {
            deck: self.deck,
            sig: self.sig,
        }
    }
}

/// One parameter, whichever of the catalogue's tables it came from.
pub struct Slot {
    pub name: Sym,
    pub ty: Type,
    pub required: bool,
    pub variadic: bool,
    /// For a range: whether it is the range a rule is worked out over, point by point,
    /// rather than the range of an axis with its ticks.
    pub sampled: bool,
}

impl Slot {
    fn is_range(&self) -> bool {
        self.name.ends_with("_range") && self.ty == Type::Base(Base::Vec)
    }
}

impl From<&Param> for Slot {
    fn from(param: &Param) -> Slot {
        Slot {
            name: param.name.clone(),
            ty: param.ty.clone(),
            required: param.required,
            variadic: matches!(param.pass, Pass::Variadic | Pass::List),
            sampled: false,
        }
    }
}

impl From<&AnimParam> for Slot {
    fn from(param: &AnimParam) -> Slot {
        let ty = match &param.ty {
            AnimParamType::Object { kind, .. } => Type::Mob(kind.clone()),
            AnimParamType::Value(ty) => ty.clone(),
        };
        Slot {
            name: param.name.clone(),
            ty,
            required: param.required,
            variadic: param.pass == Pass::Variadic,
            sampled: false,
        }
    }
}

/// A parameter name as a person would say it.
pub fn label(name: &str) -> String {
    let known = match name {
        "mobject" | "vmobject" => "object",
        "target_mobject" => "becomes",
        "tex_strings" => "formula",
        "point_or_mobject" | "mobject_or_point" => "where",
        "vectors" => "by",
        "scale_factor" => "factor",
        "filename_or_array" => "file",
        "mobjects" => "objects",
        "num_decimal_places" => "decimals",
        "at" => "at x",
        "to" => "to x",
        "dot" => "mark the point",
        _ => "",
    };
    match known {
        "" => name.replace('_', " "),
        known => known.to_owned(),
    }
}

// The properties are a form of four columns: the names, what they name, the `fx` button
// and the `×`. Each is as wide in every row, so that the rows line up.
const NAMES: f32 = 80.0;
const FX: f32 = 22.0;
const CLOSE: f32 = 24.0;

/// The name of a property, in the column of names.
pub fn name_of(ui: &mut egui::Ui, name: &str) {
    let size = egui::vec2(NAMES, ui.spacing().interact_size.y);
    ui.allocate_ui_with_layout(size, Layout::left_to_right(Align::Center), |ui| {
        ui.set_min_width(NAMES);
        ui.add(egui::Label::new(name).truncate())
            .on_hover_text(name);
    });
}

/// The label of a field of several lines in a table: level with its first line, and on one
/// line however narrow the table's column is.
pub fn label_of_lines(ui: &mut egui::Ui, label: &str) {
    ui.vertical(|ui| {
        // The field's margin.
        ui.add_space(2.0);
        ui.set_min_width(NAMES);
        ui.add(egui::Label::new(label).extend());
    });
}

/// Gives the lists and numbers drawn next in `ui` this width.
fn as_wide_as(ui: &mut egui::Ui, width: f32) {
    let spacing = ui.spacing_mut();
    spacing.combo_width = width;
    spacing.interact_size.x = width;
}

/// The room left for a list or a field in a row that has nothing after it but the columns
/// of the `fx` button and the `×`.
pub fn control_width(ui: &egui::Ui) -> f32 {
    let after = FX + CLOSE + 2.0 * ui.spacing().item_spacing.x;
    (ui.available_width() - after).max(60.0)
}

/// One row of the form: a name, what it names, and a `×` if `removable` says what that
/// removes. Returns true if the `×` was pressed.
pub fn field(
    ui: &mut egui::Ui,
    name: &str,
    removable: Option<&str>,
    contents: impl FnOnce(&mut egui::Ui),
) -> bool {
    ui.horizontal_top(|ui| {
        name_of(ui, name);
        let gap = ui.spacing().item_spacing.x;
        let width = (ui.available_width() - CLOSE - gap).max(60.0 + FX + gap);
        let size = egui::vec2(width, ui.spacing().interact_size.y);
        ui.allocate_ui_with_layout(size, Layout::top_down(Align::Min), |ui| {
            ui.set_width(width);
            as_wide_as(ui, width - FX - gap);
            contents(ui);
        });
        removable.is_some_and(|what| ui.small_button("×").on_hover_text(what).clicked())
    })
    .inner
}

/// A row too long for the column of fields: the name and the `×` on a line of their own,
/// and what is named under them, as wide as the form.
fn wide(
    ui: &mut egui::Ui,
    name: &str,
    removable: Option<&str>,
    contents: impl FnOnce(&mut egui::Ui),
) -> bool {
    let pressed = field(ui, name, removable, |_| {});
    let width = ui.available_width() - CLOSE - ui.spacing().item_spacing.x;
    let size = egui::vec2(width, ui.spacing().interact_size.y);
    ui.allocate_ui_with_layout(size, Layout::top_down(Align::Min), |ui| {
        ui.set_width(width);
        contents(ui);
    });
    pressed
}

/// Something that goes with the form and has no name, under what the names name.
pub fn under_the_fields<R>(ui: &mut egui::Ui, contents: impl FnOnce(&mut egui::Ui) -> R) -> R {
    ui.horizontal(|ui| {
        ui.add_space(NAMES + ui.spacing().item_spacing.x);
        contents(ui)
    })
    .inner
}

/// The space the `fx` column takes in a row that has no such button.
pub fn skip_fx(ui: &mut egui::Ui) {
    ui.add_space(FX + ui.spacing().item_spacing.x);
}

/// Edits `args` against the parameters `slots`: a row per argument, and a menu of the
/// settings that could still be added.
pub fn args(ui: &mut egui::Ui, scope: &Scope, slots: &[Slot], args: &mut Args) -> bool {
    let mut changed = false;
    let mut removed = None;
    for slot in slots {
        let given: Vec<usize> = (0..args.len())
            .filter(|&index| args[index].0 == slot.name)
            .collect();
        for (nth, &index) in given.iter().enumerate() {
            // What a constructor cannot do without stays, unless it is one of several.
            let removable = !slot.required || given.len() > 1;
            let remove = removable.then_some("Remove this setting");
            ui.push_id((slot.name.as_str(), nth), |ui| {
                // Code is read in lines, which the column of fields is too narrow for.
                if &*slot.name == "code"
                    && let Arg::Expr(Expr::Str(text)) = &mut args[index].1
                {
                    if wide(ui, &label(&slot.name), remove, |ui| {
                        changed |= code(ui, text)
                    }) {
                        removed = Some(index);
                    }
                    return;
                }
                // So is an object made on the spot, with all its settings.
                if matches!(args[index].1, Arg::Object(_)) {
                    if wide(ui, &label(&slot.name), remove, |ui| {
                        changed |= made_here(ui, scope, &slot.ty, &mut args[index].1)
                    }) {
                        removed = Some(index);
                    }
                    return;
                }
                let pressed = field(ui, &label(&slot.name), remove, |ui| {
                    changed |= match &mut args[index].1 {
                        Arg::Expr(expr) if slot.is_range() => range(ui, scope, expr),
                        Arg::Expr(expr) if writes_lines(slot) => {
                            expression(ui, scope, expr, Align::Min, words)
                        }
                        arg => value(ui, scope, &slot.ty, arg),
                    };
                });
                if pressed {
                    removed = Some(index);
                }
            });
        }
        if slot.required && given.is_empty() {
            field(ui, &label(&slot.name), None, |ui| {
                ui.colored_label(style::ERROR, "needed");
            });
        }
    }
    if let Some(index) = removed {
        args.remove(index);
        changed = true;
    }

    let missing = |slot: &&Slot| slot.variadic || !args.iter().any(|(name, _)| *name == slot.name);
    let addable: Vec<(&Slot, Arg)> = slots
        .iter()
        .filter(missing)
        .filter_map(|slot| Some((slot, starting_value(scope, slot)?)))
        .collect();
    if !addable.is_empty() {
        under_the_fields(ui, |ui| {
            ui.menu_button("Add setting", |ui| {
                for (slot, start) in addable {
                    if ui.button(label(&slot.name)).clicked() {
                        args.push((slot.name.clone(), start));
                        changed = true;
                        ui.close();
                    }
                }
            });
        });
    }
    changed
}

/// What a setting starts as when it is added. `None` for what cannot be edited here yet.
pub(crate) fn starting_value(scope: &Scope, slot: &Slot) -> Option<Arg> {
    let directional = ["direction", "edge", "corner", "axis", "shift", "vectors"];
    match &slot.ty {
        // Somewhere else than where a new tangent is, so that going there is seen.
        Type::Base(Base::Real) if &*slot.name == "to" => Some(3.0_f64.into()),
        Type::Base(Base::Real) => Some(1.0_f64.into()),
        Type::Base(Base::Int) => Some(1_i64.into()),
        Type::Base(Base::Bool) => Some(true.into()),
        Type::Base(Base::Str) => Some("".into()),
        Type::Base(Base::Color) => Some(Expr::konst("WHITE").into()),
        Type::Base(Base::Vec) if directional.contains(&slot.name.as_str()) => {
            Some(Expr::konst("UP").into())
        }
        // Across the frame in fine steps for a rule; a few whole ticks for an axis.
        Type::Base(Base::Vec) if slot.is_range() => Some(match (slot.sampled, &*slot.name) {
            (true, "t_range") => Expr::vec3(0.0, 1.0, 0.01).into(),
            (true, _) => Expr::vec3(-7.0, 7.0, 0.05).into(),
            (false, "y_range") => Expr::vec3(-3.0, 3.0, 1.0).into(),
            (false, _) => Expr::vec3(-5.0, 5.0, 1.0).into(),
        }),
        Type::Base(Base::Vec) => Some(Expr::vec3(0.0, 0.0, 0.0).into()),
        Type::Mob(kind) => {
            let fits = |object: &&ObjectState| scope.sig.is_subkind(&object.kind, kind);
            let object = scope.objects.iter().rev().find(fits)?;
            Some((&Place::var(object.var)).into())
        }
        Type::Union(options) if options.contains(&Type::Base(Base::Vec)) => {
            Some(Expr::vec3(0.0, 0.0, 0.0).into())
        }
        Type::Rate => Some(Arg::rate("smooth")),
        // The identity, or a point that moves to the right; its parameter gets a variable
        // of its own when the step goes into the deck.
        Type::Fun(_, Base::Vec) => {
            let along = [Expr::Var(UNBOUND), Expr::Real(0.0), Expr::Real(0.0)];
            Some(Arg::fun(UNBOUND, Expr::Vec3(Box::new(along))))
        }
        Type::Fun(..) => Some(Arg::fun(UNBOUND, Expr::Var(UNBOUND))),
        Type::Union(_) => Some(0.0_f64.into()),
    }
}

/// Edits one argument according to the type its parameter has.
pub fn value(ui: &mut egui::Ui, scope: &Scope, ty: &Type, arg: &mut Arg) -> bool {
    match arg {
        Arg::Rate(rate) => rate_choice(ui, scope, rate),
        Arg::Object(_) => made_here(ui, scope, ty, arg),
        Arg::Fun { param, body } => {
            let mut changed = false;
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("{} ↦", scope.pretty().var(*param))).monospace())
                    .on_hover_text("A rule: what comes out for each value that goes in.");
                changed = formula(ui, &scope.inside(*param), body);
            });
            changed
        }
        // An object is chosen, never computed.
        Arg::Expr(expr) => match ty {
            Type::Mob(kind) => object(ui, scope, kind, expr),
            _ => expression(ui, scope, expr, Align::Center, |ui, scope, expr| {
                typed(ui, scope, ty, expr)
            }),
        },
    }
}

/// An object that has no name because it is made right where it is used: what a formula
/// becomes, say. Its settings, and a menu for having one of the named objects instead.
fn made_here(ui: &mut egui::Ui, scope: &Scope, ty: &Type, arg: &mut Arg) -> bool {
    let Arg::Object(inline) = arg else {
        return false;
    };
    let any = Sym::from(suit_sig::ROOT_KIND);
    let kind = match ty {
        Type::Mob(kind) => kind,
        _ => &any,
    };
    let before = inline.item.clone();
    let chosen = instead(ui, scope, kind);
    ui.push_id("made here", |ui| {
        edit_object(ui, scope, &mut inline.item, true, None)
    });
    let changed = inline.item != before || chosen.is_some();
    if let Some(place) = chosen {
        *arg = Arg::from(&place);
    }
    changed
}

/// A value: with the widget `plain` where it is a plain one, and as a formula where it is
/// computed or where that was asked for with the `fx` button. `align` is where the button
/// goes beside the widget: at the top (`Min`) of one of several lines.
fn expression(
    ui: &mut egui::Ui,
    scope: &Scope,
    expr: &mut Expr,
    align: Align,
    plain: impl FnOnce(&mut egui::Ui, &Scope, &mut Expr) -> bool,
) -> bool {
    let asked = ui.id().with("as a formula");
    let mut as_formula = ui.data(|data| data.get_temp::<bool>(asked).unwrap_or(false));
    let mut changed = false;
    // As `ui.horizontal`, which always centres.
    let line = egui::vec2(ui.available_width(), ui.spacing().interact_size.y);
    ui.allocate_ui_with_layout(line, Layout::right_to_left(align), |ui| {
        let shown = as_formula || !is_plain(expr);
        let hint = match shown {
            true => {
                "This is a formula: it can use numbers, names of objects and values, \
                     and what objects can be asked, like circle.center or t.value."
            }
            false => "Write this as a formula instead, to compute it from other things.",
        };
        let button = egui::Button::selectable(shown, RichText::new("fx").small())
            .min_size(egui::vec2(FX, 0.0));
        let pressed = ui.add(button).on_hover_text(hint).clicked();
        let rest = egui::vec2(ui.available_width(), line.y);
        ui.allocate_ui_with_layout(rest, Layout::top_down(Align::Min), |ui| {
            ui.set_width(rest.x);
            as_wide_as(ui, rest.x);
            changed = match as_formula {
                true => formula(ui, scope, expr),
                false => plain(ui, scope, expr),
            };
        });
        if pressed {
            as_formula = !as_formula;
        }
    });
    ui.data_mut(|data| data.insert_temp(asked, as_formula));
    changed
}

/// Whether `expr` is written out rather than computed.
fn is_plain(expr: &Expr) -> bool {
    let numeral = |expr: &Expr| matches!(expr, Expr::Real(_) | Expr::Int(_));
    match expr {
        Expr::Vec3(parts) => parts.iter().all(numeral),
        Expr::Call { fun, args } if &**fun == "*" => {
            matches!(args.as_slice(), [amount, Expr::Const(_)] if numeral(amount))
        }
        Expr::If { .. } | Expr::Query { .. } | Expr::Call { .. } => false,
        _ => true,
    }
}

/// The widget for a value of type `ty`. Each falls back to a formula for what it cannot show.
fn typed(ui: &mut egui::Ui, scope: &Scope, ty: &Type, expr: &mut Expr) -> bool {
    match ty {
        Type::Base(Base::Real) => real(ui, scope, expr),
        Type::Base(Base::Int) => int(ui, scope, expr),
        Type::Base(Base::Bool) => boolean(ui, scope, expr),
        Type::Base(Base::Str) => text(ui, scope, expr),
        Type::Base(Base::Color) => color(ui, scope, expr),
        Type::Base(Base::Vec) => vector(ui, scope, expr),
        Type::Mob(kind) => object(ui, scope, kind, expr),
        Type::Union(options) => {
            let kind = options.iter().find_map(|option| match option {
                Type::Mob(kind) => Some(kind),
                _ => None,
            });
            match kind {
                Some(kind) if options.contains(&Type::Base(Base::Vec)) => {
                    point_or_object(ui, scope, kind, expr)
                }
                _ => formula(ui, scope, expr),
            }
        }
        Type::Fun(..) | Type::Rate => formula(ui, scope, expr),
    }
}

/// A formula, typed in. What is typed is taken as soon as it is a formula; until then the
/// field says what is wrong with it and the value stays as it was.
pub fn formula(ui: &mut egui::Ui, scope: &Scope, expr: &mut Expr) -> bool {
    let names = scope.names();
    let id = ui.id().with("formula");
    let field = id.with("field");
    // What is in the field, and what is the matter with it.
    let kept = ui.data(|data| data.get_temp::<(String, Option<String>)>(id));
    let typing = ui.memory(|memory| memory.has_focus(field));
    // While nobody is typing, the field shows the formula as it is.
    let (mut text, mut problem) = kept
        .filter(|_| typing)
        .unwrap_or_else(|| (formula::write(expr, &names), None));
    let mut changed = false;
    ui.vertical(|ui| {
        let mut output = egui::TextEdit::singleline(&mut text)
            .id(field)
            .font(egui::TextStyle::Monospace)
            .desired_width(f32::INFINITY)
            .show(ui);
        take_the_keyboard(ui, &mut output, text.chars().count());
        if output.response.response.changed() {
            match formula::parse(&text, &names) {
                // A part that is not there would stop Manim at this step.
                Ok(read) => match scope.no_such_part_in(&read) {
                    Some(missing) => problem = Some(missing),
                    None => {
                        changed = read != *expr;
                        *expr = read;
                        problem = None;
                    }
                },
                Err(mistake) => problem = Some(mistake.message),
            }
        }
        // It may also have been there when the formula was written, and not be any more.
        let gone = problem.is_none().then(|| scope.no_such_part_in(expr));
        if let Some(problem) = problem.as_ref().or(gone.flatten().as_ref()) {
            ui.colored_label(style::ERROR, problem);
        }
    });
    ui.data_mut(|data| data.insert_temp(id, (text, problem)));
    changed
}

fn real(ui: &mut egui::Ui, scope: &Scope, expr: &mut Expr) -> bool {
    let mut number = match expr {
        Expr::Real(number) => *number,
        Expr::Int(number) => *number as f64,
        other => return formula(ui, scope, other),
    };
    let changed = ui
        .add(
            egui::DragValue::new(&mut number)
                .speed(0.02)
                .max_decimals(3),
        )
        .changed();
    if changed {
        *expr = Expr::Real(number);
    }
    changed
}

fn int(ui: &mut egui::Ui, scope: &Scope, expr: &mut Expr) -> bool {
    match expr {
        Expr::Int(number) => ui.add(egui::DragValue::new(number).speed(0.1)).changed(),
        other => formula(ui, scope, other),
    }
}

fn boolean(ui: &mut egui::Ui, scope: &Scope, expr: &mut Expr) -> bool {
    match expr {
        Expr::Bool(flag) => ui.checkbox(flag, "").changed(),
        other => formula(ui, scope, other),
    }
}

/// Under this name in the window's memory: when a text setting was asked to take the
/// keyboard.
const TYPE_HERE: &str = "type here";

/// Has the first text or formula drawn next take the keyboard with all of it selected, so
/// that what is typed replaces it: for a text or a graph that has just been put on the
/// slide, or that was double-clicked.
pub fn type_into_the_text(ctx: &egui::Context) {
    let now = ctx.input(|input| input.time);
    ctx.data_mut(|data| data.insert_temp(egui::Id::new(TYPE_HERE), now));
}

/// Gives the field just drawn the keyboard, with its `length` characters selected, if
/// that was asked for a moment ago and no field before it has taken it.
fn take_the_keyboard(ui: &egui::Ui, output: &mut egui::text_edit::TextEditOutput, length: usize) {
    let now = ui.input(|input| input.time);
    let asked = ui.data_mut(|data| data.remove_temp::<f64>(egui::Id::new(TYPE_HERE)));
    // A wish that found no field at the time has lapsed.
    if asked.is_some_and(|at| now - at < 1.0) {
        let response = &output.response.response;
        response.request_focus();
        let all = egui::text::CCursorRange::two(
            egui::text::CCursor::new(0),
            egui::text::CCursor::new(length),
        );
        output.state.cursor.set_char_range(Some(all));
        output.state.clone().store(ui.ctx(), response.id);
    }
}

/// Code, which has lines and is laid out in columns: a field of several lines, in a face
/// whose letters are all as wide.
fn code(ui: &mut egui::Ui, text: &mut String) -> bool {
    let mut output = egui::TextEdit::multiline(text)
        .code_editor()
        .desired_rows(6)
        .desired_width(f32::INFINITY)
        .show(ui);
    take_the_keyboard(ui, &mut output, text.chars().count());
    output.response.response.changed()
}

/// Whether `slot` is the words of a text or of LaTeX, which may run over several lines.
fn writes_lines(slot: &Slot) -> bool {
    matches!(&*slot.name, "text" | "tex_strings") && slot.ty == STR
}

/// The words of a text or of LaTeX, which may run over several lines: Enter starts a new
/// one, as in any editor, and the text on the slide breaks there too.
fn words(ui: &mut egui::Ui, scope: &Scope, expr: &mut Expr) -> bool {
    let Expr::Str(text) = expr else {
        return formula(ui, scope, expr);
    };
    let mut output = egui::TextEdit::multiline(text)
        .desired_rows(2)
        .desired_width(f32::INFINITY)
        .show(ui);
    take_the_keyboard(ui, &mut output, text.chars().count());
    let response = output
        .response
        .response
        .on_hover_text("Enter starts a new line.");
    response.changed()
}

fn text(ui: &mut egui::Ui, scope: &Scope, expr: &mut Expr) -> bool {
    match expr {
        Expr::Str(text) => {
            let mut output = egui::TextEdit::singleline(text)
                .desired_width(f32::INFINITY)
                .show(ui);
            take_the_keyboard(ui, &mut output, text.chars().count());
            output.response.response.changed()
        }
        other => formula(ui, scope, other),
    }
}

/// The settings of a graph that are its own: where it is drawn, and its asymptotes. The
/// rule and the rest are settings like any other. `var` is the graph, for saying what
/// Manim found when it made it.
pub fn graph(ui: &mut egui::Ui, scope: &Scope, args: &mut Args, var: Option<VarId>) -> bool {
    let names = scope.names();
    let found = var.and_then(|var| scope.found_by(var));
    /// Whether an argument is the one called `name`.
    fn is(name: &str) -> impl Fn(&(Sym, Arg)) -> bool + '_ {
        move |(given, _)| &**given == name
    }
    let mut changed = false;

    // Where: stretches written by hand, or nothing for wherever the rule has a value.
    let given: Vec<(Expr, Expr)> = args
        .iter()
        .filter(|arg| is("on")(arg))
        .filter_map(|(_, arg)| match arg {
            Arg::Expr(Expr::Vec3(parts)) => Some((parts[0].clone(), parts[1].clone())),
            _ => None,
        })
        .collect();
    let id = ui.id().with("drawn on");
    let field_id = id.with("field");
    let kept = ui.data(|data| data.get_temp::<(String, Option<String>)>(id));
    let typing = ui.memory(|memory| memory.has_focus(field_id));
    let (mut text, mut problem) = kept
        .filter(|_| typing)
        .unwrap_or_else(|| (formula::write_stretches(&given, &names), None));
    field(ui, "drawn on", None, |ui| {
        let edit = egui::TextEdit::singleline(&mut text)
            .id(field_id)
            .font(egui::TextStyle::Monospace)
            .hint_text("wherever it has a value")
            .desired_width(ui.spacing().combo_width);
        let response = ui.add(edit).on_hover_text(
            "Leave this empty and the graph is drawn wherever its rule has a value. Or say \
             where yourself: [0.1, 7], or several stretches, [-1, -0.1] ∪ [0.1, 1].",
        );
        if response.changed() {
            match formula::parse_stretches(&text, &names) {
                Ok(read) => {
                    changed |= read != given;
                    args.retain(|arg| !is("on")(arg));
                    let stretch =
                        |(from, to)| Arg::Expr(Expr::Vec3(Box::new([from, to, Expr::Real(0.0)])));
                    args.extend(read.into_iter().map(|ends| ("on".into(), stretch(ends))));
                    problem = None;
                }
                Err(mistake) => problem = Some(mistake.message),
            }
        }
    });
    if let Some(problem) = &problem {
        ui.colored_label(style::ERROR, problem);
    }
    ui.data_mut(|data| data.insert_temp(id, (text, problem)));
    if let Some(found) = found {
        if found.pieces.is_empty() {
            let nowhere = "The rule has no value anywhere here, so nothing is drawn.";
            ui.colored_label(style::WARNING, nowhere);
        } else if found.missing || found.pieces != found.asked {
            ui.weak(format!(
                "Drawn on {}: where the rule has a value near the picture.",
                stretches(&found.pieces)
            ));
        }
    }

    // Asymptotes: found whether shown or not, so that the box can say what it would show.
    let mut shown = args
        .iter()
        .any(|(name, arg)| &**name == "asymptotes" && *arg == Arg::Expr(Expr::Bool(true)));
    ui.horizontal(|ui| {
        if ui.checkbox(&mut shown, "Show asymptotes").changed() {
            args.retain(|arg| !is("asymptotes")(arg));
            if shown {
                args.push(("asymptotes".into(), true.into()));
            }
            changed = true;
        }
        if let Some(found) = found {
            let number = |value: &f64| format!("{}", (value * 1000.0).round() / 1000.0 + 0.0);
            let lines = found.vertical.iter().map(|x| format!("x = {}", number(x)));
            let levels = found
                .horizontal
                .iter()
                .map(|y| format!("y = {}", number(y)));
            let all: Vec<String> = lines.chain(levels).collect();
            ui.weak(match all.is_empty() {
                true => "none found".to_owned(),
                false => format!("found: {}", all.join(", ")),
            });
        }
    });
    changed
}

/// A range: where it starts, where it ends, and how far apart the points in it are.
fn range(ui: &mut egui::Ui, scope: &Scope, expr: &mut Expr) -> bool {
    let plain = |part: &Expr| matches!(part, Expr::Real(_) | Expr::Int(_));
    let Expr::Vec3(parts) = expr else {
        return formula(ui, scope, expr);
    };
    if !parts.iter().all(plain) {
        return formula(ui, scope, expr);
    }
    let mut changed = false;
    ui.vertical(|ui| {
        for (part, what) in parts.iter_mut().zip(["from", "to", "step"]) {
            ui.push_id(what, |ui| changed |= part_of(ui, scope, what, part));
        }
    });
    changed
}

/// One number of several that make up a value, after a word that says which.
fn part_of(ui: &mut egui::Ui, scope: &Scope, what: &str, part: &mut Expr) -> bool {
    ui.horizontal(|ui| {
        let size = egui::vec2(32.0, ui.spacing().interact_size.y);
        ui.allocate_ui_with_layout(size, Layout::left_to_right(Align::Center), |ui| {
            ui.set_min_width(size.x);
            ui.weak(what);
        });
        // To the end of the other fields, not into the column of the `fx` button.
        let after = size.x + ui.spacing().item_spacing.x;
        ui.spacing_mut().interact_size.x = ui.spacing().combo_width - after;
        real(ui, scope, part)
    })
    .inner
}

/// The named colours people reach for first; the rest follow in alphabetical order.
const FIRST_COLOURS: [&str; 13] = [
    "WHITE", "GRAY", "BLACK", "RED", "ORANGE", "YELLOW", "GREEN", "TEAL", "BLUE", "PURPLE", "PINK",
    "GOLD", "MAROON",
];

fn color(ui: &mut egui::Ui, scope: &Scope, expr: &mut Expr) -> bool {
    let named = |name: &str| match scope.sig.consts.get(name) {
        Some(Constant::Color(rgba)) => Some(*rgba),
        _ => None,
    };
    let (current, shown) = match &*expr {
        Expr::Const(name) => match named(name) {
            Some(rgba) => (rgba, name.to_string()),
            None => return formula(ui, scope, expr),
        },
        Expr::Color(rgba) => (*rgba, rgba.hex()),
        _ => return formula(ui, scope, expr),
    };
    let mut changed = false;
    ui.horizontal(|ui| {
        // The swatch is also a picker, for colours that have no name.
        let [r, g, b, a] = current.0;
        let mut picked = Color32::from_rgba_unmultiplied(r, g, b, a);
        let width = ui.spacing().combo_width;
        ui.spacing_mut().interact_size.x = 32.0;
        ui.spacing_mut().combo_width = width - 32.0 - ui.spacing().item_spacing.x;
        if ui.color_edit_button_srgba(&mut picked).changed() {
            *expr = Expr::Color(Rgba(picked.to_srgba_unmultiplied()));
            changed = true;
        }
        egui::ComboBox::from_id_salt("colour")
            .selected_text(shown.clone())
            .show_ui(ui, |ui| {
                let rest = scope
                    .sig
                    .consts
                    .keys()
                    .map(Sym::as_str)
                    .filter(|name| !FIRST_COLOURS.contains(name));
                for name in FIRST_COLOURS.into_iter().chain(rest) {
                    if named(name).is_some() && ui.selectable_label(shown == name, name).clicked() {
                        *expr = Expr::konst(name);
                        changed = true;
                    }
                }
            });
    });
    changed
}

const DIRECTIONS: [&str; 9] = [
    "UP", "DOWN", "LEFT", "RIGHT", "UL", "UR", "DL", "DR", "ORIGIN",
];

/// The three ways a point or displacement is usually written.
#[derive(Clone, Copy, PartialEq)]
enum VectorForm {
    Direction,
    Scaled,
    Point,
}

fn vector(ui: &mut egui::Ui, scope: &Scope, expr: &mut Expr) -> bool {
    let direction_of = |expr: &Expr| match expr {
        Expr::Const(name) if DIRECTIONS.contains(&name.as_str()) => Some(name.clone()),
        _ => None,
    };
    let form = match &*expr {
        // Two fields for a point of the slide. One in front of it or behind has a third
        // number, which they would hide.
        Expr::Vec3(parts)
            if parts
                .iter()
                .all(|part| matches!(part, Expr::Real(_) | Expr::Int(_)))
                && matches!(parts[2], Expr::Real(0.0) | Expr::Int(0)) =>
        {
            VectorForm::Point
        }
        Expr::Call { fun, args } if &**fun == "*" => match args.as_slice() {
            [Expr::Real(_), direction] if direction_of(direction).is_some() => VectorForm::Scaled,
            _ => return formula(ui, scope, expr),
        },
        other if direction_of(other).is_some() => VectorForm::Direction,
        _ => return formula(ui, scope, expr),
    };

    let mut changed = false;
    ui.vertical(|ui| {
        let mut wanted = form;
        let names = [
            (VectorForm::Direction, "direction"),
            (VectorForm::Scaled, "distance"),
            (VectorForm::Point, "point"),
        ];
        let current = names
            .iter()
            .find(|(candidate, _)| *candidate == form)
            .map_or("", |(_, name)| name);
        egui::ComboBox::from_id_salt("form")
            .selected_text(current)
            .show_ui(ui, |ui| {
                for (candidate, name) in names {
                    ui.selectable_value(&mut wanted, candidate, name);
                }
            });
        if wanted != form {
            *expr = convert(scope, expr, wanted);
            changed = true;
            return;
        }
        ui.horizontal(|ui| match expr {
            Expr::Vec3(parts) => {
                ui.vertical(|ui| {
                    for (part, axis) in parts.iter_mut().zip(["x", "y"]) {
                        ui.push_id(axis, |ui| changed |= part_of(ui, scope, axis, part));
                    }
                });
            }
            Expr::Call { args, .. } => {
                if let [amount, direction] = args.as_mut_slice() {
                    // Both share the line: a short number, and the direction the rest.
                    let width = ui.spacing().combo_width;
                    let gap = ui.spacing().item_spacing.x;
                    ui.spacing_mut().interact_size.x = 48.0;
                    ui.spacing_mut().combo_width = width - 48.0 - 2.0 * gap - 8.0;
                    changed |= real(ui, scope, amount);
                    ui.weak("×");
                    changed |= direction_choice(ui, direction);
                }
            }
            direction => changed |= direction_choice(ui, direction),
        });
    });
    changed
}

fn direction_choice(ui: &mut egui::Ui, expr: &mut Expr) -> bool {
    let Expr::Const(current) = expr else {
        return false;
    };
    let mut changed = false;
    egui::ComboBox::from_id_salt("direction")
        .selected_text(current.as_str())
        .show_ui(ui, |ui| {
            for name in DIRECTIONS {
                if ui.selectable_label(&**current == name, name).clicked() {
                    *current = name.into();
                    changed = true;
                }
            }
        });
    changed
}

/// The same vector written in another form, as far as the forms allow.
fn convert(scope: &Scope, expr: &Expr, to: VectorForm) -> Expr {
    let constant = |name: &str| match scope.sig.consts.get(name) {
        Some(Constant::Vec(vector)) => *vector,
        _ => [0.0; 3],
    };
    let (direction, amount, point) = match expr {
        Expr::Const(name) => (name.to_string(), 1.0, constant(name)),
        Expr::Call { args, .. } => match args.as_slice() {
            [Expr::Real(amount), Expr::Const(name)] => (
                name.to_string(),
                *amount,
                constant(name).map(|c| c * amount),
            ),
            _ => ("UP".to_owned(), 1.0, [0.0; 3]),
        },
        Expr::Vec3(parts) => {
            let number = |part: &Expr| match part {
                Expr::Real(number) => *number,
                Expr::Int(number) => *number as f64,
                _ => 0.0,
            };
            (
                "UP".to_owned(),
                1.0,
                [number(&parts[0]), number(&parts[1]), number(&parts[2])],
            )
        }
        _ => ("UP".to_owned(), 1.0, [0.0; 3]),
    };
    match to {
        VectorForm::Direction => Expr::konst(&direction),
        VectorForm::Scaled => Expr::call("*", vec![Expr::Real(amount), Expr::konst(&direction)]),
        VectorForm::Point => Expr::vec3(point[0], point[1], point[2]),
    }
}

/// A position given either as a point or as "where that object is".
fn point_or_object(ui: &mut egui::Ui, scope: &Scope, kind: &Sym, expr: &mut Expr) -> bool {
    let is_object = matches!(expr, Expr::Place(_) | Expr::Var(_));
    let mut wants_object = is_object;
    let mut changed = false;
    ui.vertical(|ui| {
        let shown = if is_object { "object" } else { "position" };
        egui::ComboBox::from_id_salt("anchor")
            .selected_text(shown)
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut wants_object, true, "object");
                ui.selectable_value(&mut wants_object, false, "position");
            });
        if wants_object != is_object {
            let fits = |object: &&ObjectState| scope.sig.is_subkind(&object.kind, kind);
            *expr = match scope.objects.iter().rev().find(fits) {
                Some(object) if wants_object => Expr::Place(Place::var(object.var)),
                _ => Expr::vec3(0.0, 0.0, 0.0),
            };
            changed = true;
        } else if is_object {
            changed |= object(ui, scope, kind, expr);
        } else {
            changed |= vector(ui, scope, expr);
        }
    });
    changed
}

fn rate_choice(ui: &mut egui::Ui, scope: &Scope, rate: &mut Sym) -> bool {
    let mut changed = false;
    egui::ComboBox::from_id_salt("rate")
        .selected_text(rate.as_str())
        .show_ui(ui, |ui| {
            for name in scope.sig.rates.keys() {
                if ui.selectable_label(*rate == *name, name.as_str()).clicked() {
                    *rate = name.clone();
                    changed = true;
                }
            }
        });
    changed
}
