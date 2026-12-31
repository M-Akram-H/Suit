//! The window driven the way a person drives it: clicks, keys and drags, with no display and
//! no Manim. Where the canvas needs a picture of the scene, the test supplies one.

use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    sync::Arc,
};

use eframe::egui::{
    self, Key, Modifiers, ViewportCommand, ViewportEvent, ViewportId, accesskit::Role,
};
use egui_kittest::{
    Harness,
    kittest::{By, NodeT, Queryable},
};
use suit_codegen::pretty::Pretty;
use suit_core::{Anim, Call, Command, Deck, DeckConfig, Expr, Object, Time, VarId};
use suit_engine::{Session, library::Library};
use suit_render::{Bounds, Clip, Drawn, Outline, Part, Snapshot, Snapshots};
use suit_ui::{Mode, Order, SuitApp};

type Window = Harness<'static, SuitApp>;

fn open(session: Session) -> Window {
    let mut window = Harness::builder()
        .with_size(egui::vec2(1480.0, 920.0))
        .with_max_steps(40)
        .build_ui_state(
            |ui, app: &mut SuitApp| app.show(ui),
            SuitApp::new(session, None),
        );
    window.run_ok();
    window
}

/// Clicks the button called `button`, first bringing it into view as a person scrolls to
/// what is below the edge of a panel.
fn press(window: &mut Window, button: &str) {
    window
        .get_by_role_and_label(Role::Button, button)
        .scroll_to_me();
    window.run_ok();
    window.get_by_role_and_label(Role::Button, button).click();
    window.run_ok();
}

fn headlines(window: &Window) -> Vec<String> {
    let session = &window.state().session;
    let pretty = Pretty {
        deck: &session.deck,
        sig: &session.sig,
    };
    session
        .steps()
        .iter()
        .map(|node| pretty.headline(&node.item))
        .collect()
}

fn text_of_step(window: &Window, step: usize) -> String {
    let session = &window.state().session;
    Pretty {
        deck: &session.deck,
        sig: &session.sig,
    }
    .command(&session.steps()[step].item)
}

#[test]
fn an_object_from_the_bar_lands_on_the_slide() {
    let mut window = open(Session::blank());
    press(&mut window, "Circle");
    assert_eq!(headlines(&window), ["New circle (Circle)", "Create circle"]);
    assert_eq!(window.state().session.step, Some(1));
    assert!(
        window.state().picked.is_some(),
        "the new object is the one further steps are about"
    );

    press(&mut window, "Formula");
    assert_eq!(
        headlines(&window)[2..],
        ["New formula (MathTex)", "Write formula"]
    );
    assert!(window.state().session.checked.diagnostics.is_empty());
}

#[test]
fn steps_are_selected_deleted_and_brought_back() {
    let mut window = open(Session::blank());
    press(&mut window, "Square");
    press(&mut window, "New square (Square)");
    assert_eq!(window.state().session.step, Some(0));

    window.key_press(Key::Delete);
    window.run_ok();
    assert_eq!(headlines(&window), ["Create square"]);
    // Creating a square that was never made is a problem, and the window says so.
    assert!(
        window
            .query_by_label_contains("does not exist yet")
            .is_some()
    );

    press(&mut window, "Undo");
    assert_eq!(headlines(&window), ["New square (Square)", "Create square"]);
    press(&mut window, "Redo");
    assert_eq!(headlines(&window), ["Create square"]);
}

#[test]
fn arrow_keys_walk_through_the_steps() {
    let mut window = open(Session::blank());
    press(&mut window, "Dot");
    for expected in [Some(0), None, None] {
        window.key_press(Key::ArrowUp);
        window.run_ok();
        assert_eq!(window.state().session.step, expected);
    }
    window.key_press(Key::ArrowDown);
    window.run_ok();
    assert_eq!(window.state().session.step, Some(0));
}

#[test]
fn steps_are_added_and_reordered_with_the_buttons() {
    let mut window = open(Session::blank());
    press(&mut window, "Star");
    press(&mut window, "Pause");
    press(&mut window, "Animate");
    assert_eq!(headlines(&window)[2..], ["Pause 1 s", "Indicate star"]);

    press(&mut window, "Move step earlier");
    assert_eq!(headlines(&window)[2..], ["Indicate star", "Pause 1 s"]);
    assert_eq!(window.state().session.step, Some(2));
    press(&mut window, "Hide");
    press(&mut window, "Show");
    assert_eq!(headlines(&window)[3..5], ["Hide star", "Show star"]);
    assert!(window.state().session.checked.diagnostics.is_empty());

    press(&mut window, "Delete");
    assert_eq!(headlines(&window)[3..], ["Hide star", "Pause 1 s"]);
}

#[test]
fn the_step_buttons_wait_for_an_object() {
    let mut window = open(Session::blank());
    window
        .get_by_role_and_label(Role::Button, "Animate")
        .click();
    window.run_ok();
    assert_eq!(
        headlines(&window),
        [] as [&str; 0],
        "there is nothing to animate yet"
    );
    press(&mut window, "Pause");
    assert_eq!(headlines(&window), ["Pause 1 s"]);
}

#[test]
fn slides_are_added_configured_and_moved() {
    let mut window = open(Session::blank());
    press(&mut window, "Add slide");
    assert_eq!(window.state().session.deck.slides.len(), 2);
    assert_eq!(window.state().session.slide, 1);

    window
        .get_by_role_and_label(Role::CheckBox, "Loop until I move on")
        .click();
    window.run_ok();
    assert!(window.state().session.deck.slides[1].config.looping);

    press(&mut window, "Move slide earlier");
    let titles: Vec<&str> = window
        .state()
        .session
        .deck
        .slides
        .iter()
        .map(|s| s.title.as_str())
        .collect();
    assert_eq!(titles, ["Slide 2", "Slide 1"]);
    press(&mut window, "Slide 2: Slide 1");
    assert_eq!(window.state().session.slide, 1);

    press(&mut window, "Delete this slide");
    assert_eq!(window.state().session.deck.slides.len(), 1);
}

#[test]
fn a_point_shows_every_number_it_has() {
    let mut deck = Deck::new(DeckConfig::default());
    let mut slide = deck.add_slide("One");
    let flat = Call::new("move_to").arg("point_or_mobject", Expr::vec3(1.0, 2.0, 0.0));
    let deep = Call::new("move_to").arg("point_or_mobject", Expr::vec3(1.0, 2.0, 3.0));
    slide.object("near", Object::new("Circle").then(flat));
    slide.object("far", Object::new("Circle").then(deep));
    let mut session = Session::from_template(&deck);
    for (step, whole) in [(0, false), (1, true)] {
        session.select(0, Some(step));
        let window = open(std::mem::replace(&mut session, Session::blank()));
        let written = By::new().role(Role::TextInput).value("(1.0, 2.0, 3.0)");
        assert_eq!(window.query(written).is_some(), whole);
        session = Session::from_template(&deck);
    }
}

/// The library's mapping of two sets, with what Manim says `f` is made of: the ovals with
/// their elements, and the arrows. The step that draws attention to `b` is selected.
fn the_mapping() -> Window {
    let library = Library::builtin();
    let mut items = library.items.iter();
    let item = items.find(|item| item.name == "A function as a mapping");
    let mut session = Session::from_template(&item.unwrap().deck);
    let part = |label: &str, parts: Vec<Option<Part>>| Part {
        label: label.to_owned(),
        parts,
    };
    let set = |elements: &[&str]| {
        let mut parts = vec![Some(part("Ellipse", vec![]))];
        parts.extend(elements.iter().map(|name| Some(part(name, vec![]))));
        Some(part("a set", parts))
    };
    let arrow = || Some(part("Arrow", vec![None, Some(part("the tip", vec![]))]));
    let arrows = Some(part("4 × Arrow", (0..4).map(|_| arrow()).collect()));
    let sets = [
        set(&["“1”", "“2”", "“3”", "“4”"]),
        set(&["“a”", "“b”", "“c”"]),
        arrows,
    ];
    let f = session.checked.slides[0].exit[0].var;
    let made = Arc::new(part("Mapping", sets.into_iter().collect()));
    let shown = |node| Snapshot {
        slide: 0,
        node,
        drawn: Vec::new(),
        boxes: BTreeMap::new(),
        parts: BTreeMap::from([(f, made.clone())]),
    };
    let nodes = session.steps().iter().map(|node| Some(node.id));
    let steps = std::iter::once(None).chain(nodes).map(shown).collect();
    session.snapshots = Snapshots {
        steps,
        ..Snapshots::default()
    };
    let last = session.steps().len() - 1;
    session.select(0, Some(last));
    open(session)
}

#[test]
fn a_part_of_an_object_can_be_chosen_from_the_menu() {
    let mut window = the_mapping();
    let last = window.state().session.steps().len() - 1;
    let says = |window: &Window| text_of_step(window, last);
    assert!(says(&window).contains("f[1][2]"), "{}", says(&window));

    let over = |window: &mut Window, label: &str| {
        let at = window.get_by_label(label).rect().center();
        window.hover_at(at);
        window.run_ok();
    };
    press(&mut window, "Choose an object");
    // The menu of the parts opens beside the object, and that of their parts beside them.
    over(&mut window, "f");
    over(&mut window, "f[1] a set");
    window.get_by_label_contains("“b”").click();
    window.run_ok();
    assert!(says(&window).contains("f[1][2]"), "“b” is what it was");

    press(&mut window, "Choose an object");
    over(&mut window, "f");
    over(&mut window, "f[1] a set");
    window.get_by_label_contains("“a”").click();
    window.run_ok();
    assert!(says(&window).contains("f[1][1]"), "{}", says(&window));
    assert!(window.query_by_label_contains("“a”").is_none(), "it closes");

    // A click on the name itself means the whole object.
    press(&mut window, "Choose an object");
    window.get_by_label("f").click();
    window.run_ok();
    assert!(says(&window).contains("Indicate(f,"), "{}", says(&window));
}

#[test]
fn an_object_can_be_typed_and_a_wrong_name_is_said_to_be_wrong() {
    let mut window = the_mapping();
    let last = window.state().session.steps().len() - 1;
    let says = |window: &Window| text_of_step(window, last);
    type_out(&mut window, "f[1][2]", "f[1][1]");
    assert!(says(&window).contains("f[1][1]"), "{}", says(&window));
    window.key_press(Key::Enter);
    window.run_ok();

    for (wrong, why) in [
        ("f[1][7]", "f[1] has only 4 parts, f[1][0] to f[1][3]."),
        ("g", "There is no object called “g” here."),
    ] {
        // On the way to a wrong name is a right one, `f[1]`, which nobody meant.
        type_out(&mut window, "f[1][1]", wrong);
        assert!(window.query_by_label(why).is_some(), "{why}");
        assert!(says(&window).contains("f[1][1]"), "nothing has changed");
        // Leaving the field does not hide that it was wrong, or what the step still does.
        window.key_press(Key::Enter);
        window.run_ok();
        assert!(window.query_by_label(why).is_some(), "{why}");
        assert!(
            window
                .query_by_label("Until then this stays f[1][1].")
                .is_some()
        );
        type_out(&mut window, wrong, "f[1][1]");
        assert!(window.query_by_label(why).is_none(), "it is right again");
        window.key_press(Key::Enter);
        window.run_ok();
    }

    // An element taken out of the mapping: the step that used it says so.
    let session = &mut window.state_mut().session;
    for snapshot in &mut session.snapshots.steps {
        for made in snapshot.parts.values_mut() {
            Arc::make_mut(made).parts[1].as_mut().unwrap().parts.pop();
            Arc::make_mut(made).parts[1].as_mut().unwrap().parts.pop();
            Arc::make_mut(made).parts[1].as_mut().unwrap().parts.pop();
        }
    }
    window.run_ok();
    let gone = "f[1] has only one part, f[1][0].";
    assert!(window.query_by_label(gone).is_some());
}

#[test]
fn a_group_s_members_can_be_changed_afterwards() {
    let mut session = Session::blank();
    let vars: Vec<VarId> = ["Circle", "Square", "Triangle"]
        .into_iter()
        .map(|ctor| session.add_object(ctor).unwrap())
        .collect();
    session.add_group(&vars[..2]).unwrap();
    let made = session.steps().len() - 1;
    let mut window = open(session);
    let says = |window: &Window| text_of_step(window, made);
    assert!(
        says(&window).contains("circle, square"),
        "{}",
        says(&window)
    );
    press(&mut window, "Add another object");
    assert!(says(&window).contains("circle, square, triangle"));
    assert!(window.state().session.checked.diagnostics.is_empty());
    window
        .get_all_by_role_and_label(Role::Button, "×")
        .next()
        .unwrap()
        .click();
    window.run_ok();
    let members = says(&window);
    assert!(members.contains("(square, triangle)"), "{members}");
    // Only whole objects go into a group.
    rewrite(&mut window, "square", "square[0]");
    assert!(
        window
            .query_by_label_contains("not a part of one")
            .is_some()
    );
}

#[test]
fn an_object_made_on_the_spot_can_be_edited_and_replaced() {
    let mut deck = Deck::new(DeckConfig::default());
    let mut slide = deck.add_slide("One");
    let first = slide.object("first", Object::new("MathTex").arg("tex_strings", "a"));
    slide.object("other", Object::new("MathTex").arg("tex_strings", "c"));
    slide.play(vec![Anim::prim("Write").arg("vmobject", &first)]);
    let becomes = Object::new("MathTex").arg("tex_strings", "b");
    let turn = Anim::prim("Transform").arg("mobject", &first);
    slide.play(vec![turn.arg("target_mobject", becomes)]);
    let mut session = Session::from_template(&deck);
    assert_eq!(session.checked.diagnostics, []);
    session.select(0, Some(3));
    let mut window = open(session);
    let says = |window: &Window| text_of_step(window, 3);

    // Its own settings are there, as they are where an object with a name is made.
    let field = By::new().role(Role::MultilineTextInput).value("b");
    window.get(field).focus();
    window.run_ok();
    window.event(egui::Event::Text("x".to_owned()));
    window.run_ok();
    let changed = says(&window);
    assert!(
        changed.contains("bx") || changed.contains("xb"),
        "{changed}"
    );

    // And one of the named objects can stand there instead.
    press(&mut window, "Use an object there is");
    window.get_by_label_contains("other (not").click();
    window.run_ok();
    assert!(
        says(&window).contains("Transform(first, other"),
        "{}",
        says(&window)
    );
}

#[test]
fn an_animation_can_be_changed_into_another() {
    let mut window = open(Session::blank());
    press(&mut window, "Text");
    assert_eq!(text_of_step(&window, 1), "play(Write(text))");

    // The first drop-down of the step chooses the animation.
    window.get_by_value("Write").click();
    window.run_ok();
    press(&mut window, "FadeIn");
    // FadeIn calls its object `mobject` where Write says `vmobject`; the object carries over.
    assert_eq!(text_of_step(&window, 1), "play(FadeIn(text))");
    let Command::Play { anims } = &window.state().session.steps()[1].item else {
        panic!()
    };
    let Anim::Prim { args, .. } = &anims[0].item else {
        panic!()
    };
    assert_eq!(args[0].0.as_str(), "mobject");
    assert!(window.state().session.checked.diagnostics.is_empty());
}

// ── The canvas ───────────────────────────────────────────────────────────────

/// A deck with one circle, and a picture of it as Manim would report: made at the origin,
/// two units across, and after the last step centred on `now`.
fn with_a_circle(now: [f32; 2]) -> (Window, VarId) {
    let mut session = Session::blank();
    let var = session.add_object("Circle").unwrap();
    let at = |[x, y]: [f32; 2], on: bool| {
        let rect = [x - 1.0, y - 1.0, x + 1.0, y + 1.0];
        let square = [
            [rect[0], rect[1]],
            [rect[2], rect[1]],
            [rect[2], rect[3]],
            [rect[0], rect[3]],
        ];
        // Four straight sides, each written as a cubic curve.
        let mut points = vec![square[0]];
        for side in 0..4 {
            let (from, to) = (square[side], square[(side + 1) % 4]);
            points.extend([from, to, to]);
        }
        let outline = Outline {
            points,
            closed: true,
        };
        let drawn = Drawn {
            owners: vec![(var, vec![])],
            paths: vec![outline],
            fill: [1.0; 4],
            stroke: [1.0; 4],
            stroke_width: 4.0,
            picture: None,
        };
        (
            if on { vec![drawn] } else { Vec::new() },
            BTreeMap::from([(var, Bounds { rect, on })]),
        )
    };
    let ids: Vec<_> = session.steps().iter().map(|node| node.id).collect();
    let snapshot = |node, (drawn, boxes)| Snapshot {
        slide: 0,
        node,
        drawn,
        boxes,
        parts: BTreeMap::new(),
    };
    session.snapshots = Snapshots {
        steps: vec![
            snapshot(None, (Vec::new(), BTreeMap::new())),
            snapshot(Some(ids[0]), at([0.0, 0.0], false)),
            snapshot(Some(ids[1]), at(now, true)),
        ],
        ..Snapshots::default()
    };
    (open(session), var)
}

/// Where a scene point is on screen, and how many scene units one screen point is.
fn on_canvas(window: &Window, [x, y]: [f32; 2]) -> (egui::Pos2, f32) {
    let canvas = window.get_by_label("Canvas").rect().shrink(18.0);
    let height = match canvas.width() / canvas.height() > 16.0 / 9.0 {
        true => canvas.height(),
        false => canvas.width() * 9.0 / 16.0,
    };
    let scale = 8.0 / height;
    (canvas.center() + egui::vec2(x / scale, -y / scale), scale)
}

fn drag(window: &mut Window, from: egui::Pos2, by: egui::Vec2) {
    window.hover_at(from);
    window.step();
    window.drag_at(from);
    window.step();
    for part in [0.3, 0.7, 1.0] {
        window.hover_at(from + by * part);
        window.step();
    }
    window.drop_at(from + by);
    window.run_ok();
}

/// The point the step moves its object to, if it is a `move_to` of some kind.
fn destination(window: &Window, step: usize) -> [f64; 2] {
    let call = match &window.state().session.steps()[step].item {
        Command::LetObject { value, .. } => match &value.item {
            Object::Chain { call, .. } => call,
            other => panic!("not placed: {other:?}"),
        },
        Command::Play { anims } => match &anims[0].item {
            Anim::Animate { calls, .. } => &calls[0],
            other => panic!("not a change: {other:?}"),
        },
        Command::Apply { call, .. } => call,
        other => panic!("not a move: {other:?}"),
    };
    assert_eq!(call.method.as_str(), "move_to");
    let suit_core::Arg::Expr(Expr::Vec3(parts)) = &call.args[0].1 else {
        panic!()
    };
    let number = |part: &Expr| match part {
        Expr::Real(number) => *number,
        other => panic!("not a number: {other:?}"),
    };
    [number(&parts[0]), number(&parts[1])]
}

#[test]
fn clicking_the_canvas_picks_what_is_there() {
    let (mut window, var) = with_a_circle([0.0, 0.0]);
    window.state_mut().picked = None;
    let (centre, scale) = on_canvas(&window, [0.0, 0.0]);
    window.get_by_label("Canvas").click();
    window.run_ok();
    assert_eq!(
        window.state().picked,
        Some(var),
        "the canvas's centre is inside the circle"
    );

    // Three units to the right there is nothing.
    window.hover_at(centre + egui::vec2(3.0 / scale, 0.0));
    window.step();
    window.drag_at(centre + egui::vec2(3.0 / scale, 0.0));
    window.step();
    window.drop_at(centre + egui::vec2(3.0 / scale, 0.0));
    window.run_ok();
    assert_eq!(window.state().picked, None);
}

#[test]
fn dragging_an_object_that_has_not_moved_says_where_it_starts() {
    let (mut window, _) = with_a_circle([0.0, 0.0]);
    let (centre, scale) = on_canvas(&window, [0.0, 0.0]);
    drag(&mut window, centre, egui::vec2(2.0 / scale, -1.0 / scale));

    assert_eq!(
        headlines(&window),
        ["New circle (Circle)", "Create circle"],
        "no step was added"
    );
    let [x, y] = destination(&window, 0);
    assert!(
        (x - 2.0).abs() < 0.02 && (y - 1.0).abs() < 0.02,
        "moved to ({x}, {y})"
    );
    assert!(
        window.query_by_label("Glide there").is_none(),
        "and nothing was asked"
    );

    press(&mut window, "Undo");
    assert_eq!(text_of_step(&window, 0), "circle = Circle()");
}

#[test]
fn dragging_an_object_that_has_moved_asks_what_is_meant() {
    // Something moved the circle two units to the right after it was made.
    let (mut window, _) = with_a_circle([2.0, 0.0]);
    let (grab, scale) = on_canvas(&window, [2.0, 0.0]);
    drag(&mut window, grab, egui::vec2(-3.0 / scale, -2.0 / scale));
    assert_eq!(
        headlines(&window).len(),
        2,
        "nothing changes until the question is answered"
    );

    press(&mut window, "Glide there");
    assert_eq!(headlines(&window)[2..], ["Change circle: move_to"]);
    let [x, y] = destination(&window, 2);
    assert!(
        (x + 1.0).abs() < 0.02 && (y - 2.0).abs() < 0.02,
        "moved to ({x}, {y})"
    );
    let session = &window.state().session;
    assert_eq!(
        session.checked.notes[&session.steps()[2].id].frames,
        60,
        "gliding takes a second"
    );
}

#[test]
fn a_drag_can_be_called_off() {
    let (mut window, _) = with_a_circle([2.0, 0.0]);
    let (grab, scale) = on_canvas(&window, [2.0, 0.0]);
    drag(&mut window, grab, egui::vec2(1.0 / scale, 0.0));
    press(&mut window, "Cancel");
    assert_eq!(headlines(&window), ["New circle (Circle)", "Create circle"]);
    assert_eq!(window.state().session.can_undo(), Some("Add object"));
}

// ── Playing ──────────────────────────────────────────────────────────────────

/// What Manim would report for a slide of `frames` frames in which nothing changes.
fn recording(frames: usize) -> Clip {
    let dot = Outline {
        points: vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
        closed: false,
    };
    let drawn = Drawn {
        owners: Vec::new(),
        paths: vec![dot],
        fill: [1.0; 4],
        stroke: [1.0; 4],
        stroke_width: 4.0,
        picture: None,
    };
    Clip {
        pool: vec![drawn],
        frames: vec![vec![0]; frames],
        marks: Vec::new(),
        error: None,
    }
}

/// A window whose slide has been recorded as `frames` frames at 60 fps. The harness moves
/// time on a quarter of a second, fifteen frames, with every frame it draws.
fn with_a_recording(looping: bool, frames: usize) -> Window {
    let (mut window, _) = with_a_circle([0.0, 0.0]);
    let session = &mut window.state_mut().session;
    session.edit_slide(|slide| slide.config.looping = looping);
    session.install_recording(recording(frames));
    window.run_ok();
    window
}

fn play(window: &mut Window) {
    window.get_by_role_and_label(Role::Button, "Play").click();
    window.step();
}

#[test]
fn a_slide_plays_through_and_rests_on_its_last_frame() {
    let mut window = with_a_recording(false, 30);
    assert_eq!(
        window.state().playing_frame(),
        None,
        "nothing plays until asked"
    );

    play(&mut window);
    assert_eq!(window.state().playing_frame(), Some(0));
    assert!(window.state().is_playing());
    window.step();
    assert_eq!(window.state().playing_frame(), Some(15));
    window.step();
    assert_eq!(
        window.state().playing_frame(),
        Some(29),
        "it stops on the last frame"
    );
    assert!(!window.state().is_playing());
    window.step();
    assert_eq!(window.state().playing_frame(), Some(29));

    // Playing again starts from the top.
    play(&mut window);
    assert_eq!(window.state().playing_frame(), Some(0));
}

#[test]
fn space_pauses_and_carries_on() {
    let mut window = with_a_recording(false, 90);
    // A key press is two frames to the harness: the key going down, which starts the
    // slide, and the key coming up a quarter of a second later.
    window.key_press(Key::Space);
    window.step();
    assert_eq!(window.state().playing_frame(), Some(15));

    window.key_press(Key::Space);
    window.step();
    assert!(!window.state().is_playing());
    assert_eq!(
        window.state().playing_frame(),
        Some(15),
        "paused before the clock moved it on"
    );
    window.step();
    assert_eq!(
        window.state().playing_frame(),
        Some(15),
        "time passes, the frame stays"
    );

    // It carries on from where it paused, not from where the clock has got to meanwhile.
    window.key_press(Key::Space);
    window.step();
    assert_eq!(window.state().playing_frame(), Some(30));
    assert!(window.state().is_playing());
}

#[test]
fn a_looping_slide_starts_over() {
    let mut window = with_a_recording(true, 30);
    play(&mut window);
    let mut seen = vec![window.state().playing_frame().unwrap()];
    for _ in 0..4 {
        window.step();
        seen.push(window.state().playing_frame().unwrap());
    }
    assert_eq!(seen, [0, 15, 0, 15, 0]);
    assert!(window.state().is_playing());
}

#[test]
fn selecting_or_editing_goes_back_to_the_steps() {
    let mut window = with_a_recording(false, 30);
    play(&mut window);
    press(&mut window, "New circle (Circle)");
    assert_eq!(
        window.state().playing_frame(),
        None,
        "choosing a step ends the playback"
    );

    play(&mut window);
    assert!(
        window.state().playing_frame().is_some(),
        "the recording is still good"
    );
    press(&mut window, "Back to editing");
    assert_eq!(window.state().playing_frame(), None);

    // An edit makes the recording stale, so there is nothing left to play from.
    play(&mut window);
    press(&mut window, "Pause");
    assert!(window.state().session.clip().is_none());
    assert_eq!(window.state().playing_frame(), None);
}

// ── Presenting ───────────────────────────────────────────────────────────────

/// A deck of three slides, the first two recorded as thirty frames each, the third not
/// recorded yet. Presenting starts with the first.
fn presenting_three_slides() -> Window {
    let mut session = Session::blank();
    session.add_object("Circle");
    for _ in 0..2 {
        session.add_slide();
        session.insert_step(Command::Wait {
            duration: Time::from_secs(0.5),
        });
    }
    session.install_recording_for(0, recording(30));
    session.install_recording_for(1, recording(30));
    session.select(0, None);
    let mut window = open(session);
    window
        .get_by_role_and_label(Role::Button, "Present")
        .click();
    window.step();
    assert!(window.state().is_presenting());
    window
}

/// A key press is two frames to the harness, a quarter of a second apart: the key going
/// down, which is acted on, and the key coming up.
fn key(window: &mut Window, key: Key) -> Option<(usize, Option<usize>)> {
    window.key_press(key);
    window.step();
    window.state().presenting()
}

fn wait(window: &mut Window) -> Option<(usize, Option<usize>)> {
    window.step();
    window.state().presenting()
}

#[test]
fn presenting_plays_a_slide_and_waits_for_a_key() {
    let mut window = presenting_three_slides();
    assert_eq!(wait(&mut window), Some((0, Some(0))));
    assert_eq!(wait(&mut window), Some((0, Some(15))));
    assert_eq!(wait(&mut window), Some((0, Some(29))));
    assert_eq!(
        wait(&mut window),
        Some((0, Some(29))),
        "it rests on its last frame"
    );
    // None of the editor is there while presenting.
    assert!(window.query_by_label("Slides").is_none());

    assert_eq!(key(&mut window, Key::ArrowRight), Some((1, Some(15))));
    assert_eq!(
        key(&mut window, Key::ArrowLeft),
        Some((0, Some(15))),
        "previous starts that slide over"
    );
}

#[test]
fn reverse_rewinds_and_next_plays_it_forwards_again() {
    let mut window = presenting_three_slides();
    wait(&mut window);
    assert_eq!(key(&mut window, Key::ArrowRight), Some((1, Some(15))));
    // The slide before, backwards: thirty frames, of which fifteen are gone by key-up.
    assert_eq!(key(&mut window, Key::V), Some((0, Some(14))));
    assert_eq!(wait(&mut window), Some((0, Some(0))));
    assert_eq!(
        key(&mut window, Key::ArrowRight),
        Some((0, Some(15))),
        "the same slide, forwards"
    );
    assert_eq!(
        key(&mut window, Key::R),
        Some((0, Some(15))),
        "replay starts it over"
    );
}

#[test]
fn space_holds_the_slide_and_next_lets_it_go() {
    let mut window = presenting_three_slides();
    wait(&mut window);
    assert_eq!(
        key(&mut window, Key::Space),
        Some((0, Some(0))),
        "held where it was"
    );
    assert_eq!(wait(&mut window), Some((0, Some(0))));
    // While held, next means carry on, not the next slide.
    assert_eq!(key(&mut window, Key::ArrowRight), Some((0, Some(15))));
}

#[test]
fn a_click_is_next_and_an_unrecorded_slide_is_waited_for() {
    let mut window = presenting_three_slides();
    wait(&mut window);
    window.get_by_label("Presentation").click();
    window.step();
    assert_eq!(window.state().presenting().map(|(slide, _)| slide), Some(1));
    // The third slide has no recording yet: nothing to show, and the clock does not run.
    assert_eq!(key(&mut window, Key::ArrowRight), Some((2, None)));
    assert_eq!(wait(&mut window), Some((2, None)));
    window
        .state_mut()
        .session
        .install_recording_for(2, recording(30));
    assert_eq!(
        wait(&mut window),
        Some((2, Some(0))),
        "it starts when the recording arrives"
    );
    assert_eq!(
        key(&mut window, Key::ArrowRight),
        Some((2, Some(29))),
        "there is no slide after the last"
    );
}

#[test]
fn leaving_returns_to_the_slide_that_was_showing() {
    let mut window = presenting_three_slides();
    wait(&mut window);
    key(&mut window, Key::ArrowRight);
    window.key_press(Key::Escape);
    window.run_ok();
    assert!(!window.state().is_presenting());
    assert_eq!(window.state().session.slide, 1);
    assert!(
        window.query_by_label("Slides").is_some(),
        "the editor is back"
    );

    // F5 starts from the selected slide.
    window.key_press(Key::F5);
    window.step();
    assert_eq!(wait(&mut window).map(|(slide, _)| slide), Some(1));
}

// ── Files and leaving ────────────────────────────────────────────────────────

/// An empty folder that belongs to one test.
fn scratch(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    folder.canonicalize().unwrap()
}

/// Replaces what is in the text field called `label`.
fn retype(window: &mut Window, label: &str, text: &str) {
    window.get_by_label(label).click();
    window.run_ok();
    window.key_combination_modifiers(Modifiers::COMMAND, &[Key::A]);
    window.get_by_label(label).type_text(text);
    window.run_ok();
}

fn menu(window: &mut Window, menu: &str, item: &str) {
    press(window, menu);
    press(window, item);
}

#[test]
fn a_deck_is_saved_and_opened_by_walking_through_folders() {
    let folder = scratch("browsing");
    fs::create_dir_all(folder.join("talks")).unwrap();
    fs::write(folder.join("notes.txt"), "not a deck").unwrap();
    let mut session = Session::blank();
    session.save_as(&folder.join("first.suit.json")).unwrap();
    let mut window = open(session);
    press(&mut window, "Circle");
    assert!(window.state().session.is_dirty());

    // Saving under another name, one folder down.
    menu(&mut window, "Menu", "Save as…");
    assert!(
        window.query_by_label("notes.txt").is_none(),
        "only decks and folders are listed"
    );
    press(&mut window, "talks");
    retype(&mut window, "File name", "second");
    press(&mut window, "Save");
    let second = folder.join("talks/second.suit.json");
    assert!(second.is_file(), "the ending was added");
    assert_eq!(
        window.state().session.path.as_deref(),
        Some(second.as_path())
    );
    assert!(!window.state().session.is_dirty());

    // Saving over a file takes saying so twice.
    press(&mut window, "Square");
    menu(&mut window, "Menu", "Save as…");
    press(&mut window, "Save");
    assert!(window.query_by_label_contains("already there").is_some());
    assert!(window.state().session.is_dirty(), "nothing was written yet");
    press(&mut window, "Save");
    assert!(!window.state().session.is_dirty());

    // Back up to the first deck, by walking there.
    menu(&mut window, "Menu", "Open…");
    press(&mut window, "↑ Up");
    window.get_by_label("first.suit.json").click();
    window.run_ok();
    press(&mut window, "Open");
    let first = folder.join("first.suit.json");
    assert_eq!(
        window.state().session.path.as_deref(),
        Some(first.as_path())
    );
    assert!(
        headlines(&window).is_empty(),
        "the deck that was saved empty"
    );

    // A file that is not a deck is refused where it is chosen.
    fs::write(folder.join("broken.suit.json"), "{").unwrap();
    menu(&mut window, "Menu", "Open…");
    window.get_by_label("broken.suit.json").click();
    window.run_ok();
    press(&mut window, "Open");
    assert!(window.query_by_label_contains("is not a deck").is_some());
    press(&mut window, "Cancel");
    assert_eq!(
        window.state().session.path.as_deref(),
        Some(first.as_path())
    );
}

/// What the window asked of the system in the last frame.
fn asked_of_the_window(window: &Window) -> Vec<ViewportCommand> {
    let output = window.output().viewport_output.get(&ViewportId::ROOT);
    output.map_or(Vec::new(), |output| output.commands.clone())
}

fn close_the_window(window: &mut Window) {
    let viewports = &mut window.input_mut().viewports;
    let root = viewports.entry(ViewportId::ROOT).or_default();
    root.events.push(ViewportEvent::Close);
    window.step();
}

#[test]
fn closing_with_unsaved_changes_asks_first() {
    let folder = scratch("closing");
    let mut window = open(Session::blank());
    close_the_window(&mut window);
    assert!(
        !asked_of_the_window(&window).contains(&ViewportCommand::CancelClose),
        "nothing to lose, nothing to ask"
    );

    press(&mut window, "Circle");
    close_the_window(&mut window);
    assert!(asked_of_the_window(&window).contains(&ViewportCommand::CancelClose));
    window.run_ok();
    assert!(window.query_by_label_contains("not saved").is_some());
    press(&mut window, "Keep editing");
    assert!(window.query_by_label_contains("not saved").is_none());

    // Saving first: the deck has no file yet, so one is asked for, and then the window goes.
    close_the_window(&mut window);
    window.run_ok();
    press(&mut window, "Save them");
    retype(&mut window, "Folder", &folder.display().to_string());
    window.key_press(Key::Enter);
    window.run_ok();
    retype(&mut window, "File name", "kept");
    window.get_by_role_and_label(Role::Button, "Save").click();
    // A click is three frames; the window is told to close in one of them.
    let mut asked = Vec::new();
    for _ in 0..3 {
        window.step();
        asked.extend(asked_of_the_window(&window));
    }
    assert!(folder.join("kept.suit.json").is_file());
    assert!(asked.contains(&ViewportCommand::Close));
}

#[test]
fn the_notes_say_what_to_say_and_what_comes_next() {
    let mut session = Session::sample();
    session.install_recording_for(0, recording(30));
    session.install_recording_for(1, recording(30));
    let mut window = open(session);
    press(&mut window, "Present");
    assert!(window.query_by_label_contains("Welcome everyone").is_none());

    window.key_press(Key::N);
    window.step();
    assert!(window.query_by_label_contains("Welcome everyone").is_some());
    assert!(window.query_by_label("Slide 1 of 6").is_some());
    assert!(window.query_by_label("Next: Shapes").is_some());

    // The keys still belong to the presentation, once.
    assert_eq!(
        key(&mut window, Key::ArrowRight).map(|(slide, _)| slide),
        Some(1)
    );
    assert!(window.query_by_label("Slide 2 of 6").is_some());
    assert!(window.query_by_label("No notes for this slide.").is_some());
    assert!(window.query_by_label("Next: Dots").is_some());

    window.key_press(Key::N);
    window.step();
    assert!(
        window.query_by_label("Slide 2 of 6").is_none(),
        "N puts them away again"
    );
}

#[test]
fn how_a_presentation_runs_is_chosen_in_the_slideshow_tools() {
    let mut session = Session::blank();
    session.add_object("Circle");
    session.install_recording(recording(30));
    let mut window = open(session);
    press(&mut window, "Slideshow");
    for choice in [
        "Wait for a key before the first slide",
        "Leave after the last slide",
    ] {
        window.get_by_label(choice).click();
        window.run_ok();
    }
    window.key_press(Key::Escape);
    window.run_ok();
    assert!(window.state().present_options.start_paused);

    press(&mut window, "Present");
    assert_eq!(wait(&mut window), Some((0, Some(0))));
    assert_eq!(wait(&mut window), Some((0, Some(0))), "it waits for a key");
    assert_eq!(key(&mut window, Key::ArrowRight), Some((0, Some(15))));
    assert_eq!(wait(&mut window), Some((0, Some(29))));
    // Past the only slide: back in the editor.
    window.key_press(Key::ArrowRight);
    window.run_ok();
    assert!(!window.state().is_presenting());
}

// ── Building blocks ──────────────────────────────────────────────────────────

/// Replaces what is in the text field that now says `shown`, letter by letter as a person
/// types: what stands there halfway is seen too.
fn type_out(window: &mut Window, shown: &str, text: &str) {
    let (first, rest) = text.split_at(1);
    rewrite(window, shown, first);
    for letter in rest.chars() {
        window.event(egui::Event::Text(letter.to_string()));
        window.run_ok();
    }
}

/// Replaces what is in the text field that now says `shown`.
fn rewrite(window: &mut Window, shown: &str, text: &str) {
    let field = |window: &Window| {
        let says = By::new().role(Role::TextInput).value(shown);
        window.get(says).rect().center()
    };
    window
        .get(By::new().role(Role::TextInput).value(shown))
        .scroll_to_me();
    window.run_ok();
    let at = field(window);
    window.hover_at(at);
    window.drag_at(at);
    window.drop_at(at);
    window.run_ok();
    window.key_combination_modifiers(Modifiers::COMMAND, &[Key::A]);
    window.event(egui::Event::Text(text.to_owned()));
    window.run_ok();
}

#[test]
fn a_setting_can_be_a_formula() {
    let mut window = open(Session::blank());
    menu(&mut window, "More objects", "Named value");
    assert_eq!(headlines(&window), ["Value value"]);
    rewrite(&mut window, "1.0", "3 / 4");
    assert_eq!(text_of_step(&window, 0), "value = 3 / 4");

    press(&mut window, "Circle");
    press(&mut window, "New circle (Circle)");
    menu(&mut window, "Add setting", "radius");
    assert_eq!(text_of_step(&window, 1), "circle = Circle(radius = 1.0)");
    // A plain number has a plain field; fx turns it into a formula.
    press(&mut window, "fx");
    rewrite(&mut window, "1.0", "2 * value");
    assert_eq!(
        text_of_step(&window, 1),
        "circle = Circle(radius = 2 * value)"
    );
    assert_eq!(window.state().session.checked.diagnostics, []);

    // What is not a formula is said to be so, and changes nothing.
    rewrite(&mut window, "2 * value", "2 * valu");
    assert!(
        window
            .query_by_label_contains("nothing called “valu”")
            .is_some()
    );
    assert_eq!(
        text_of_step(&window, 1),
        "circle = Circle(radius = 2 * value)"
    );
    // What is one but makes no sense goes to the checker, like everything else.
    rewrite(&mut window, "2 * valu", "\"big\"");
    assert_eq!(
        text_of_step(&window, 1),
        "circle = Circle(radius = \"big\")"
    );
    assert_eq!(window.state().session.checked.diagnostics.len(), 1);
}

#[test]
fn a_graph_is_made_and_its_rule_rewritten() {
    let mut window = open(Session::blank());
    menu(&mut window, "More objects", "Graph of a function");
    assert_eq!(headlines(&window), ["New graph (Plot)", "Create graph"]);
    assert_eq!(text_of_step(&window, 0), "graph = Plot(x ↦ sin(x))");

    // Its rule is at hand without going to the step that makes it.
    rewrite(&mut window, "sin(x)", "log(x)");
    assert_eq!(text_of_step(&window, 0), "graph = Plot(x ↦ log(x))");
    assert_eq!(window.state().session.checked.diagnostics, []);

    // What the graph found when Manim made it: where the rule has a value, and that it
    // runs off at zero. Left to itself it drew there, so there is nothing to put right.
    let found = |window: &mut Window, asked: [f64; 2], chosen: bool| {
        let session = &mut window.state_mut().session;
        let remark = suit_render::Remark {
            node: Some(session.steps()[0].id),
            var: session.objects()[0].var,
            what: "plot".to_owned(),
            asked: vec![asked],
            pieces: vec![[0.0, asked[1]]],
            chosen,
            missing: true,
            vertical: vec![0.0],
            ..Default::default()
        };
        session.install_snapshots(Snapshots {
            remarks: vec![remark],
            ..Snapshots::default()
        });
        window.run_ok();
    };
    found(&mut window, [-7.11, 7.11], false);
    assert!(
        window
            .query_by_label("Drawn on [0, 7.11]: where the rule has a value near the picture.")
            .is_some()
    );
    assert!(window.query_by_label("found: x = 0").is_some());
    assert!(window.query_by_label_contains("Ready to export").is_some());

    // The box may be below the edge of the panel, so it is pressed without being pointed at.
    window.get_by_label("Show asymptotes").click_accesskit();
    window.run_ok();
    assert_eq!(
        text_of_step(&window, 0),
        "graph = Plot(x ↦ log(x), asymptotes = true)"
    );

    // Where to draw can be said by hand, several stretches at once.
    rewrite(&mut window, "", "[-2; -1] union [1; 2]");
    assert_eq!(
        text_of_step(&window, 0),
        "graph = Plot(x ↦ log(x), asymptotes = true, on = (-2, -1), on = (1, 2))"
    );
    assert_eq!(window.state().session.checked.diagnostics, []);
    rewrite(&mut window, "[-2; -1] union [1; 2]", "[-7, 7");
    assert!(
        window
            .query_by_label("This stretch has no closing ].")
            .is_some()
    );
    rewrite(&mut window, "[-7, 7", "[-7, 7]");
    assert_eq!(
        text_of_step(&window, 0),
        "graph = Plot(x ↦ log(x), asymptotes = true, on = (-7, 7))"
    );

    // Told to draw where the rule has no value, the editor says so, in so many words.
    found(&mut window, [-7.0, 7.0], true);
    assert!(window.query_by_label("1 problem").is_some());
    assert!(
        window
            .query_by_label("The function “log(x)” is not defined on all of [-7, 7].")
            .is_some()
    );
    assert!(
        window
            .query_by_label("It is drawn where it has a value: [0, 7].")
            .is_some()
    );

    // What goes around another object says so when there is none.
    let mut empty = open(Session::blank());
    menu(&mut empty, "More objects", "Brace under…");
    assert!(headlines(&empty).is_empty());
    assert!(empty.query_by_label_contains("needs an object").is_some());
}

#[test]
fn an_object_keeps_doing_something() {
    let mut window = open(Session::blank());
    press(&mut window, "Circle");
    press(&mut window, "Dot");
    menu(&mut window, "More steps", "Keep doing…");
    assert_eq!(text_of_step(&window, 4), "always dot.next_to(circle, DOWN)");
    assert_eq!(window.state().session.checked.diagnostics, []);

    // With the time passed, it can also keep moving.
    window
        .get_by_label("by an amount that depends on the time passed")
        .click();
    window.run_ok();
    window.get_by_value("next to").click();
    window.run_ok();
    press(&mut window, "rotate");
    press(&mut window, "fx");
    rewrite(&mut window, "1.0", "90 * DEGREES * dt");
    assert_eq!(
        text_of_step(&window, 4),
        "every dt. dot.rotate(90 * DEGREES * dt)"
    );
    assert_eq!(window.state().session.checked.diagnostics, []);

    menu(&mut window, "More steps", "Stop keeping on");
    assert_eq!(headlines(&window)[5], "dot stops updating");
}

#[test]
fn objects_are_grouped_and_copied_from_the_steps() {
    let mut window = open(Session::blank());
    press(&mut window, "Circle");
    press(&mut window, "Square");
    menu(&mut window, "More steps", "Group…");
    // The square was picked last, so it is ticked already; one object is not a group.
    assert!(
        window
            .query_by_label_contains("Tick what belongs together")
            .is_some()
    );
    window.get_by_label("circle").click();
    window.run_ok();
    press(&mut window, "Group these");
    assert_eq!(headlines(&window)[4], "New group (group of 2)");
    assert_eq!(text_of_step(&window, 4), "group = vgroup(circle, square)");
    assert_eq!(window.state().session.checked.diagnostics, []);

    // The group is what further steps are about.
    press(&mut window, "Animate");
    assert_eq!(headlines(&window)[5], "Indicate group");
    menu(&mut window, "More steps", "Duplicate");
    assert_eq!(
        headlines(&window)[6..],
        ["New group copy (copy)", "Create group copy"]
    );
    assert_eq!(window.state().session.checked.diagnostics, []);

    // Its members are spoken for.
    menu(&mut window, "More steps", "Group…");
    assert!(window.query_by_label("circle").is_none());
    press(&mut window, "Cancel");
}

#[test]
fn the_animations_on_offer_suit_the_object() {
    let mut window = open(Session::blank());
    press(&mut window, "Circle");
    press(&mut window, "Other animations");
    assert!(window.query_by_label("Take it away").is_some());
    assert!(
        window
            .query_by_role_and_label(Role::Button, "Create")
            .is_none(),
        "it is on the slide already"
    );
    press(&mut window, "FadeOut");
    assert_eq!(headlines(&window)[2], "FadeOut circle");

    // Gone from the slide, it can only be brought back.
    press(&mut window, "Other animations");
    assert!(window.query_by_label("Take it away").is_none());
    press(&mut window, "GrowFromCenter");
    assert_eq!(headlines(&window)[3], "GrowFromCenter circle");
    assert_eq!(window.state().session.checked.diagnostics, []);
}

#[test]
fn shift_picks_several_objects_to_group() {
    // A circle three units left of the middle and a square in the middle, as Manim would
    // report them once both are on the slide.
    let mut session = Session::blank();
    let circle = session.add_object("Circle").unwrap();
    let square = session.add_object("Square").unwrap();
    let shape = |var: VarId, x: f32| {
        let rect = [x - 1.0, -1.0, x + 1.0, 1.0];
        let corners = [
            [rect[0], -1.0],
            [rect[2], -1.0],
            [rect[2], 1.0],
            [rect[0], 1.0],
        ];
        let mut points = vec![corners[0]];
        for side in 0..4 {
            let (from, to) = (corners[side], corners[(side + 1) % 4]);
            points.extend([from, to, to]);
        }
        let drawn = Drawn {
            owners: vec![(var, vec![])],
            paths: vec![Outline {
                points,
                closed: true,
            }],
            fill: [1.0; 4],
            stroke: [1.0; 4],
            stroke_width: 4.0,
            picture: None,
        };
        (drawn, (var, Bounds { rect, on: true }))
    };
    let (round, round_box) = shape(circle, -3.0);
    let (straight, straight_box) = shape(square, 0.0);
    let last = session.steps().last().map(|node| node.id);
    session.snapshots = Snapshots {
        steps: vec![Snapshot {
            slide: 0,
            node: last,
            drawn: vec![round, straight],
            boxes: BTreeMap::from([round_box, straight_box]),
            parts: BTreeMap::new(),
        }],
        ..Snapshots::default()
    };
    let mut window = open(session);
    window.state_mut().picked = None;

    let (centre, scale) = on_canvas(&window, [0.0, 0.0]);
    let on_circle = centre - egui::vec2(3.0 / scale, 0.0);
    window.hover_at(on_circle);
    window.drag_at(on_circle);
    window.drop_at(on_circle);
    window.run_ok();
    assert_eq!(window.state().picked, Some(circle));
    assert!(window.query_by_label_contains("Group these").is_none());

    // The square, with Shift: both are picked now, and can be grouped from right there.
    window
        .get_by_label("Canvas")
        .click_modifiers(Modifiers::SHIFT);
    window.run_ok();
    assert_eq!(window.state().picked, Some(circle));
    assert_eq!(window.state().picked_too, [square]);
    press(&mut window, "Group these 2…");
    press(&mut window, "Group these");
    assert_eq!(text_of_step(&window, 4), "group = vgroup(circle, square)");

    // A plain click picks one object again.
    window.get_by_label("Canvas").click();
    window.run_ok();
    assert!(window.state().picked_too.is_empty());
}

#[test]
fn animations_take_turns_and_python_fills_the_gaps() {
    let mut window = open(Session::blank());
    press(&mut window, "Circle");
    press(&mut window, "Animate");
    press(&mut window, "Add animation");
    assert_eq!(headlines(&window)[2], "Indicate circle + Indicate circle");
    press(&mut window, "Play these one after another");
    assert_eq!(headlines(&window)[2], "2 in a row");
    assert!(window.state().session.checked.diagnostics.is_empty());
    // With two animations in a row the properties are longer than their panel, and the
    // button is below its edge; it is pressed without being pointed at.
    window
        .get_by_role_and_label(Role::Button, "Play these together")
        .click_accesskit();
    window.run_ok();
    assert_eq!(headlines(&window)[2], "Indicate circle + Indicate circle");

    menu(&mut window, "More steps", "Python code");
    assert_eq!(headlines(&window)[3], "Python code");
    assert!(matches!(
        window.state().session.steps()[3].item,
        Command::Raw(_)
    ));
}

#[test]
fn pictures_are_named_from_where_the_deck_is() {
    let folder = scratch("portable");
    let elsewhere = scratch("elsewhere");
    fs::create_dir_all(folder.join("art")).unwrap();
    fs::write(folder.join("art/inside.png"), b"one picture").unwrap();
    fs::write(elsewhere.join("outside.png"), b"another picture").unwrap();
    let file_of = |session: &Session, step: usize| {
        let Command::LetObject { value, .. } = &session.steps()[step].item else {
            panic!("not an object")
        };
        let Object::Chain { base, .. } = &value.item else {
            panic!("not placed")
        };
        let Object::New { args, .. } = &base.item else {
            panic!("not made")
        };
        let suit_core::Arg::Expr(Expr::Str(file)) = &args[0].1 else {
            panic!("no file")
        };
        file.clone()
    };

    let mut session = Session::blank();
    session.save_as(&folder.join("deck.suit.json")).unwrap();
    session.add_picture(&folder.join("art/inside.png")).unwrap();
    session.add_picture(&elsewhere.join("outside.png")).unwrap();
    assert_eq!(file_of(&session, 0), "art/inside.png");
    assert_eq!(
        file_of(&session, 2),
        elsewhere.join("outside.png").display().to_string()
    );
    assert_eq!(
        session.pictures_elsewhere(),
        [elsewhere.join("outside.png")]
    );

    // Gathering copies what is elsewhere next to the deck; then the folder has it all.
    let mut window = open(session);
    menu(&mut window, "Menu", "Gather pictures");
    assert!(
        window
            .query_by_label("Copied 1 picture next to the deck.")
            .is_some()
    );
    let session = &mut window.state_mut().session;
    assert_eq!(file_of(session, 2), "pictures/outside.png");
    assert_eq!(
        fs::read(folder.join("pictures/outside.png")).unwrap(),
        b"another picture"
    );
    assert!(session.pictures_elsewhere().is_empty());

    // Saved somewhere else, the deck names the same files from there.
    let moved = scratch("moved");
    session.save_as(&moved.join("deck.suit.json")).unwrap();
    assert_eq!(
        file_of(session, 0),
        folder.join("art/inside.png").display().to_string()
    );
    assert!(!session.is_dirty());
    session.save_as(&folder.join("art/deck.suit.json")).unwrap();
    assert_eq!(file_of(session, 0), "inside.png");
}

#[test]
fn a_new_text_is_typed_into_straight_away() {
    let mut window = open(Session::blank());
    press(&mut window, "Text");
    assert_eq!(
        window.state().session.step,
        Some(1),
        "its entrance is the selected step"
    );
    // The words are there to be replaced: no step to find, nothing to click.
    window.event(egui::Event::Text("Hello there".to_owned()));
    window.run_ok();
    assert_eq!(text_of_step(&window, 0), "text = Text(\"Hello there\")");
    assert_eq!(window.state().session.step, Some(1));

    // Whatever step is selected, a picked object's own settings are at hand.
    press(&mut window, "Circle");
    assert_eq!(window.state().session.step, Some(3));
    menu(&mut window, "Add setting", "radius");
    assert_eq!(text_of_step(&window, 2), "circle = Circle(radius = 1.0)");
    press(&mut window, "Go to that step");
    assert_eq!(window.state().session.step, Some(2));
}

#[test]
fn a_text_runs_over_several_lines() {
    let mut window = open(Session::blank());
    press(&mut window, "Text");
    window.event(egui::Event::Text("Hello".to_owned()));
    window.run_ok();
    // Enter starts a new line in the words, as in any editor, rather than leaving the field.
    window.key_press(Key::Enter);
    window.run_ok();
    window.event(egui::Event::Text("there".to_owned()));
    window.run_ok();
    assert_eq!(text_of_step(&window, 0), "text = Text(\"Hello\\nthere\")");
    let session = &window.state().session;
    let Command::LetObject { value, .. } = &session.steps()[0].item else {
        panic!("not an object")
    };
    let Object::New { args, .. } = &value.item else {
        panic!("not a new object")
    };
    assert_eq!(
        args[0].1,
        suit_core::Arg::Expr(Expr::Str("Hello\nthere".into())),
        "the deck holds a real line break"
    );

    // A formula's LaTeX is typed the same way.
    press(&mut window, "Formula");
    window.event(egui::Event::Text("a = b".to_owned()));
    window.run_ok();
    window.key_press(Key::Enter);
    window.run_ok();
    window.event(egui::Event::Text("= c".to_owned()));
    window.run_ok();
    assert_eq!(
        text_of_step(&window, 2),
        "formula = MathTex(\"a = b\\n= c\")"
    );
}

#[test]
fn a_field_of_several_lines_makes_room_for_itself() {
    let field = |window: &Window| window.get_by_role(Role::MultilineTextInput).rect();
    let mut window = open(Session::sample());
    window.get_by_label_contains("New title").click();
    window.run_ok();
    let small = field(&window).height();
    // However it grows: by lines, or by words and spaces that no longer fit on one.
    let spaces = egui::Event::Text(format!("and{}more", " ".repeat(200)));
    for typed in [None, Some(spaces)] {
        window.get_by_role(Role::MultilineTextInput).focus();
        window.run_ok();
        match typed {
            None => (0..8).for_each(|_| {
                window.key_press(Key::Enter);
                window.run_ok();
            }),
            Some(event) => {
                window.event(event);
                window.run_ok();
            }
        }
        let grown = field(&window);
        assert!(grown.height() > small + 100.0, "it grew: {grown}");
        let above = window.get_by_label("A Text").rect();
        let label = window.get_by_label("text").rect();
        let below = window.get_by_label("font size").rect();
        assert!(above.bottom() <= grown.top(), "{above} is above {grown}");
        assert!(below.top() >= grown.bottom(), "{below} is below {grown}");
        assert!(
            (label.top() - grown.top()).abs() < 5.0,
            "its label {label} stays level with the first line of {grown}"
        );
    }

    // Code is as wide as it needs to be read, not as the table's column was at first.
    let mut session = Session::blank();
    session.add_object("Listing").unwrap();
    let mut window = open(session);
    window.get_by_label_contains("New code").click();
    window.run_ok();
    assert!(field(&window).width() >= 250.0);
}

#[test]
fn a_line_lying_flat_can_be_picked_and_dragged() {
    // A line from two units left of the middle to two units right: as Manim reports it,
    // its box has no height at all.
    let mut session = Session::blank();
    let var = session.add_object("Line").unwrap();
    let flat = |on: bool| {
        let drawn = Drawn {
            owners: vec![(var, vec![])],
            paths: vec![Outline {
                points: vec![[-2.0, 0.0], [-1.0, 0.0], [1.0, 0.0], [2.0, 0.0]],
                closed: false,
            }],
            fill: [0.0; 4],
            stroke: [1.0; 4],
            stroke_width: 4.0,
            picture: None,
        };
        let rect = [-2.0, 0.0, 2.0, 0.0];
        (
            if on { vec![drawn] } else { Vec::new() },
            BTreeMap::from([(var, Bounds { rect, on })]),
        )
    };
    let ids: Vec<_> = session.steps().iter().map(|node| node.id).collect();
    let snapshot = |node, (drawn, boxes)| Snapshot {
        slide: 0,
        node,
        drawn,
        boxes,
        parts: BTreeMap::new(),
    };
    session.snapshots = Snapshots {
        steps: vec![
            snapshot(None, (Vec::new(), BTreeMap::new())),
            snapshot(Some(ids[0]), flat(false)),
            snapshot(Some(ids[1]), flat(true)),
        ],
        ..Snapshots::default()
    };
    let mut window = open(session);
    window.state_mut().picked = None;

    // Grabbed a hair above it, as a hand would.
    let (on_line, scale) = on_canvas(&window, [0.5, 0.0]);
    let grab = on_line - egui::vec2(0.0, 2.0);
    drag(&mut window, grab, egui::vec2(1.0 / scale, -1.0 / scale));
    assert_eq!(window.state().picked, Some(var));
    let [x, y] = destination(&window, 0);
    assert!(
        (x - 1.0).abs() < 0.02 && (y - 1.0).abs() < 0.02,
        "moved to ({x}, {y})"
    );
}

#[test]
fn a_tangent_is_put_on_a_graph_and_sent_along_it() {
    let mut window = open(Session::blank());
    menu(&mut window, "More objects", "Tangent to a graph");
    assert!(headlines(&window).is_empty());
    assert!(
        window
            .query_by_label_contains("needs a graph to touch")
            .is_some()
    );

    menu(&mut window, "More objects", "Graph of a function");
    menu(&mut window, "More objects", "Tangent to a graph");
    assert_eq!(
        headlines(&window)[2..],
        ["New tangent (Tangent)", "Create tangent"]
    );
    assert_eq!(
        text_of_step(&window, 2),
        "tangent = Tangent(graph, dot = true, at = 1.0)"
    );
    // Where it touches, and whether the point is marked, are settings like any other.
    assert!(window.query_by_label("at x").is_some());
    assert!(window.query_by_label("mark the point").is_some());

    // Among the animations that suit it is the one that takes it along the graph.
    press(&mut window, "Other animations");
    press(&mut window, "Glide");
    assert_eq!(headlines(&window)[4], "Glide tangent");
    assert_eq!(text_of_step(&window, 4), "play(Glide(tangent, 3.0))");
    assert!(window.query_by_label("to x").is_some());
    assert_eq!(window.state().session.checked.diagnostics, []);
}

/// A deck with one object, made as given, and brought in.
fn with_one(name: &str, made: Object) -> Window {
    let mut deck = Deck::new(DeckConfig::default());
    let mut slide = deck.add_slide("Slide 1");
    let object = slide.object(name, made);
    slide.play(vec![Anim::prim("Create").arg("mobject", &object)]);
    open(Session::new(deck, None))
}

/// A deck with one object, made with an orange fill and nothing else, and brought in.
fn filled_orange(ctor: &str, name: &str) -> Window {
    let made = Object::new(ctor).arg("fill_color", Expr::konst("ORANGE"));
    with_one(name, made)
}

#[test]
fn a_colour_is_offered_where_it_shows() {
    let mut window = open(Session::blank());
    menu(&mut window, "More objects", "Graph of a function");
    menu(&mut window, "More objects", "Tangent to a graph");
    press(&mut window, "New tangent (Tangent)");
    // A line has no inside to fill. The colour on offer is the line's own.
    press(&mut window, "Add setting");
    assert!(window.query_by_label("fill color").is_none());
    assert!(window.query_by_label("fill opacity").is_none());
    press(&mut window, "color");
    assert_eq!(
        text_of_step(&window, 2),
        "tangent = Tangent(graph, dot = true, at = 1.0, color = WHITE)"
    );

    // A circle has one. The colour of the whole of it still comes first; and Manim fills
    // nothing unless told how much, so a fill colour comes with the opacity that shows it.
    // It goes in after the step that is selected.
    press(&mut window, "Circle");
    press(&mut window, "New circle (Circle)");
    press(&mut window, "Add setting");
    let top = |window: &Window, label: &str| {
        let button = window.get_by_role_and_label(Role::Button, label);
        button.rect().top()
    };
    assert!(top(&window, "color") < top(&window, "fill color"));
    press(&mut window, "fill color");
    assert_eq!(
        text_of_step(&window, 3),
        "circle = Circle(fill_color = WHITE, fill_opacity = 1.0)"
    );
    // To fill something later is likewise to say with what, and how much.
    menu(&mut window, "Then also…", "set fill");
    assert_eq!(
        text_of_step(&window, 3),
        "circle = Circle(fill_color = WHITE, fill_opacity = 1.0)\
         .set_fill(color = WHITE, opacity = 1.0)"
    );
    assert_eq!(window.state().session.checked.diagnostics, []);
}

#[test]
fn a_fill_colour_that_nothing_shows_is_put_right_with_a_click() {
    // On a line it was the line's colour that was meant.
    let mut window = filled_orange("Line", "line");
    assert!(
        window
            .query_by_label_contains("is given a fill colour, but has no inside to fill")
            .is_some()
    );
    press(&mut window, "New line (Line)");
    assert!(
        window
            .query_by_label("There is no inside to fill here.")
            .is_some()
    );
    press(&mut window, "Use color instead");
    assert_eq!(text_of_step(&window, 0), "line = Line(color = ORANGE)");
    assert!(
        window
            .query_by_label("There is no inside to fill here.")
            .is_none()
    );
    assert_eq!(window.state().session.checked.diagnostics, []);

    // On a shape it lacks the opacity that shows it.
    let mut window = filled_orange("Square", "square");
    assert!(
        window
            .query_by_label_contains("its inside starts fully transparent")
            .is_some()
    );
    press(&mut window, "New square (Square)");
    press(&mut window, "Add fill opacity");
    assert_eq!(
        text_of_step(&window, 0),
        "square = Square(fill_color = ORANGE, fill_opacity = 1.0)"
    );
    assert_eq!(window.state().session.checked.diagnostics, []);
}

#[test]
fn a_look_given_to_axes_is_moved_to_where_it_shows() {
    let unseen = "nothing here: the parts are made separately.";

    // Axes are made of parts, which what is given to the whole of them does not reach. A
    // colour and an outline are not on offer there; what is, is to colour the finished axes.
    let mut window = open(Session::blank());
    press(&mut window, "Axes");
    press(&mut window, "New axes (Axes)");
    press(&mut window, "Add setting");
    for setting in [
        "color",
        "fill color",
        "fill opacity",
        "stroke color",
        "stroke opacity",
        "stroke width",
    ] {
        assert!(window.query_by_label(setting).is_none(), "{setting}");
    }
    press(&mut window, "tips");
    menu(&mut window, "Then also…", "set color");
    assert_eq!(
        text_of_step(&window, 0),
        "axes = Axes(tips = true).set_color(WHITE)"
    );
    assert_eq!(window.state().session.checked.diagnostics, []);

    // A colour and an outline that were given all the same are said to show nothing, and
    // one click makes of them what does show: done to the new axes before anything else
    // is, the whole first, so that what is said of the outline stays.
    let made = Object::new("Axes")
        .arg("stroke_width", 6.0)
        .arg("tips", false)
        .arg("color", Expr::konst("ORANGE"))
        .then(Call::new("shift").arg("vectors", Expr::konst("UP")));
    let mut window = with_one("axes", made);
    assert!(
        window
            .query_by_label_contains("which show nothing: Manim makes its parts separately")
            .is_some()
    );
    press(&mut window, "New axes (Axes)");
    assert!(window.query_by_label_contains(unseen).is_some());
    press(&mut window, "Use set color and set stroke instead");
    assert_eq!(
        text_of_step(&window, 0),
        "axes = Axes(tips = false).set_color(ORANGE).set_stroke(width = 6.0).shift(UP)"
    );
    assert!(window.query_by_label_contains(unseen).is_none());
    assert_eq!(window.state().session.checked.diagnostics, []);

    // A grid is made the same way. Its lines have no inside, and no call would fill them:
    // a fill is said to show nothing, and can only be taken away.
    let made = Object::new("NumberPlane").arg("fill_color", Expr::konst("ORANGE"));
    let mut window = with_one("grid", made.arg("fill_opacity", 1.0));
    press(&mut window, "New grid (NumberPlane)");
    assert!(window.query_by_label_contains(unseen).is_some());
    assert!(window.query_by_label_contains("instead").is_none());
}

#[test]
fn an_outline_comes_with_the_stroke_colour_that_needs_one() {
    // A dot starts without an outline. A stroke colour chosen for it comes with the width
    // that draws one, and so does an outline drawn later.
    let mut window = open(Session::blank());
    press(&mut window, "Dot");
    press(&mut window, "New dot (Dot)");
    menu(&mut window, "Add setting", "stroke color");
    assert_eq!(
        text_of_step(&window, 0),
        "dot = Dot(stroke_color = WHITE, stroke_width = 2.0)"
    );
    menu(&mut window, "Then also…", "set stroke");
    assert_eq!(
        text_of_step(&window, 0),
        "dot = Dot(stroke_color = WHITE, stroke_width = 2.0)\
         .set_stroke(color = WHITE, width = 2.0)"
    );
    assert_eq!(window.state().session.checked.diagnostics, []);

    // An opacity is the same. A shape has an outline already, and gets no width with it.
    // Each goes in after the step that is selected.
    press(&mut window, "Text");
    press(&mut window, "New text (Text)");
    menu(&mut window, "Add setting", "stroke opacity");
    assert_eq!(
        text_of_step(&window, 1),
        "text = Text(\"Text\", stroke_opacity = 1.0, stroke_width = 2.0)"
    );
    press(&mut window, "Circle");
    press(&mut window, "New circle (Circle)");
    menu(&mut window, "Add setting", "stroke color");
    assert_eq!(
        text_of_step(&window, 2),
        "circle = Circle(stroke_color = WHITE)"
    );
    assert_eq!(window.state().session.checked.diagnostics, []);
}

#[test]
fn a_stroke_colour_that_nothing_shows_is_put_right_with_a_click() {
    let bare = "There is no outline here: the stroke width is 0.";
    let made = Object::new("Text")
        .arg("text", "a")
        .arg("stroke_color", Expr::konst("ORANGE"));
    let mut window = with_one("label", made);
    assert!(
        window
            .query_by_label_contains("is given a stroke colour, but has no outline")
            .is_some()
    );
    press(&mut window, "New label (Text)");
    assert!(window.query_by_label(bare).is_some());
    press(&mut window, "Add stroke width");
    assert_eq!(
        text_of_step(&window, 0),
        "label = Text(\"a\", stroke_color = ORANGE, stroke_width = 2.0)"
    );
    assert!(window.query_by_label(bare).is_none());
    assert_eq!(window.state().session.checked.diagnostics, []);

    // Taken away again, the width is not put back by itself: it is said, and offered.
    window
        .get_all_by_role_and_label(Role::Button, "×")
        .last()
        .expect("the width can be taken away")
        .click();
    window.run_ok();
    assert_eq!(
        text_of_step(&window, 0),
        "label = Text(\"a\", stroke_color = ORANGE)"
    );
    assert!(window.query_by_label(bare).is_some());
}

#[test]
fn a_colour_is_not_offered_where_nothing_shows_it() {
    let unseen = "“color” shows nothing here: Manim applies it to vector objects only.";

    // A number that can change is never drawn. Its colour is not on offer, which leaves
    // nothing to add once it has its value.
    let mut window = open(Session::blank());
    menu(&mut window, "More objects", "Number that can change");
    press(&mut window, "New tracker (ValueTracker)");
    assert_eq!(
        text_of_step(&window, 0),
        "tracker = ValueTracker(value = 0.0)"
    );
    let add = window.query_by_role_and_label(Role::Button, "Add setting");
    assert!(add.is_none());

    // One given all the same is said to show nothing, and can only be taken away.
    let mut deck = Deck::new(DeckConfig::default());
    let mut slide = deck.add_slide("Slide 1");
    let made = Object::new("ValueTracker").arg("color", Expr::konst("ORANGE"));
    slide.object("tracker", made);
    slide.wait(1.0);
    let mut window = open(Session::new(deck, None));
    assert!(
        window
            .query_by_label_contains("which shows nothing: Manim applies it to vector objects")
            .is_some()
    );
    press(&mut window, "New tracker (ValueTracker)");
    assert!(window.query_by_label(unseen).is_some());
    assert!(window.query_by_label_contains("instead").is_none());
}

#[test]
fn a_problem_takes_one_to_its_step() {
    let mut deck = Deck::new(DeckConfig::default());
    deck.add_slide("Slide 1").wait(1.0);
    let mut slide = deck.add_slide("Slide 2");
    slide.wait(1.0);
    let made = Object::new("Line").arg("fill_color", Expr::konst("ORANGE"));
    let line = slide.object("line", made);
    slide.play(vec![Anim::prim("Create").arg("mobject", &line)]);
    let mut window = open(Session::new(deck, None));
    assert_eq!(window.state().session.slide, 0);

    // On its words, which is where one clicks.
    window
        .get_by_label_contains("is given a fill colour")
        .click();
    window.run_ok();
    let session = &window.state().session;
    assert_eq!((session.slide, session.step), (1, Some(1)));
}

#[test]
fn the_windows_carry_the_logo() {
    let icon = SuitApp::icon().expect("the icon is a picture that can be read");
    assert_eq!((icon.width, icon.height), (256, 256));
    assert_eq!(icon.rgba.len(), 256 * 256 * 4);
    // A rounded square: nothing in its corners, and all of it in the middle.
    let alpha = |x: usize, y: usize| icon.rgba[(y * 256 + x) * 4 + 3];
    assert_eq!(
        [alpha(0, 0), alpha(255, 0), alpha(0, 255), alpha(255, 255)],
        [0; 4]
    );
    assert_eq!(alpha(128, 128), 255);
}

#[test]
fn a_step_is_copied_cut_and_pasted() {
    let mut window = open(Session::blank());
    press(&mut window, "Circle");
    press(&mut window, "New circle (Circle)");
    // With the keys, which the system hands over as "copy" and "paste".
    window.event(egui::Event::Copy);
    window.run_ok();
    window.event(egui::Event::Paste("anything".to_owned()));
    window.run_ok();
    assert_eq!(
        headlines(&window),
        [
            "New circle (Circle)",
            "New circle 2 (Circle)",
            "Create circle"
        ]
    );
    assert_eq!(window.state().session.step, Some(1));

    // From the menu, and a step that only uses an object uses the same one.
    press(&mut window, "Create circle");
    menu(&mut window, "More steps", "Copy step");
    press(&mut window, "Pause");
    menu(&mut window, "More steps", "Paste step");
    assert_eq!(headlines(&window)[3..], ["Pause 1 s", "Create circle"]);

    // Cut takes the step away and keeps it to paste.
    window.event(egui::Event::Cut);
    window.run_ok();
    assert_eq!(headlines(&window).len(), 4);
    press(&mut window, "New circle (Circle)");
    window.event(egui::Event::Paste(String::new()));
    window.run_ok();
    assert_eq!(headlines(&window)[1], "Create circle");

    // While a text is typed into, the keys are the text's.
    press(&mut window, "Text");
    let before = headlines(&window);
    window.event(egui::Event::Paste("pasted words".to_owned()));
    window.run_ok();
    assert_eq!(headlines(&window).len(), before.len());
}

#[test]
fn a_slide_is_cleared_and_duplicated() {
    let mut window = open(Session::blank());
    press(&mut window, "Circle");
    press(&mut window, "Square");
    menu(&mut window, "More steps", "Clear the slide");
    assert_eq!(
        headlines(&window).last().unwrap(),
        "FadeOut circle + FadeOut square"
    );
    assert_eq!(window.state().session.checked.diagnostics, []);

    // The slide's own settings have the button that copies it.
    press(&mut window, "Start of the slide");
    press(&mut window, "Duplicate this slide");
    let session = &window.state().session;
    assert_eq!(session.deck.slides.len(), 2);
    assert_eq!(session.slide, 1);
    assert_eq!(session.deck.slides[1].title, "Slide 1 copy");
    assert_eq!(headlines(&window)[0], "New circle 2 (Circle)");
    assert_eq!(session.checked.diagnostics, []);
}

#[test]
fn the_decks_settings_are_changed_in_their_window() {
    let mut window = open(Session::blank());
    menu(&mut window, "Menu", "Deck settings…");
    assert!(
        window
            .query_by_label_contains("always 8 units high")
            .is_some()
    );
    window.get_by_label_contains("1440×1080").click();
    window.run_ok();
    assert!(window.query_by_label_contains("10.67 units").is_some());
    window
        .get_by_role_and_label(Role::RadioButton, "30")
        .click();
    window.run_ok();
    press(&mut window, "White");
    assert_eq!(
        window.state().session.deck.config,
        DeckConfig::default(),
        "nothing changes before Apply"
    );
    press(&mut window, "Apply");
    let config = &window.state().session.deck.config;
    assert_eq!((config.width, config.height, config.fps), (1440, 1080, 30));
    assert_eq!(config.background, suit_core::Rgba::WHITE);
    assert!(
        window
            .query_by_label_contains("1440×1080 at 30 fps")
            .is_some()
    );
    assert!(
        window.query_by_label("Deck settings").is_none(),
        "the window has closed"
    );

    // Cancel leaves the deck as it is, and Undo takes the change back.
    menu(&mut window, "Menu", "Deck settings…");
    window.get_by_label_contains("3840×2160").click();
    window.run_ok();
    press(&mut window, "Cancel");
    assert_eq!(window.state().session.deck.config.width, 1440);
    press(&mut window, "Undo");
    assert_eq!(window.state().session.deck.config, DeckConfig::default());
}

#[test]
fn decks_opened_lately_are_offered_again() {
    let folder = scratch("lately");
    let mut first = Session::blank();
    first.save_as(&folder.join("first.suit.json")).unwrap();
    let mut second = Session::blank();
    second.add_object("Circle").unwrap();
    second.save_as(&folder.join("second.suit.json")).unwrap();
    let list = folder.join("recent.json");

    // Each deck that is opened goes to the head of the list, which is kept in a file.
    for session in [first, second] {
        let app = SuitApp::new(session, None).remembering_decks_in(list.clone());
        drop(app);
    }
    let kept: Vec<PathBuf> = serde_json::from_str(&fs::read_to_string(&list).unwrap()).unwrap();
    assert_eq!(
        kept,
        [
            folder.join("second.suit.json"),
            folder.join("first.suit.json")
        ]
    );

    let mut window = Harness::builder()
        .with_size(egui::vec2(1480.0, 920.0))
        .with_max_steps(40)
        .build_ui_state(
            |ui, app: &mut SuitApp| app.show(ui),
            SuitApp::new(Session::blank(), None).remembering_decks_in(list.clone()),
        );
    window.run_ok();
    press(&mut window, "Menu");
    window.get_by_label_contains("Open recent").click();
    window.run_ok();
    press(&mut window, "second.suit.json");
    assert_eq!(
        window.state().session.path.as_deref(),
        Some(folder.join("second.suit.json").as_path())
    );
    assert_eq!(headlines(&window).len(), 2);

    // A deck that is gone is not offered.
    fs::remove_file(folder.join("first.suit.json")).unwrap();
    press(&mut window, "Menu");
    window.get_by_label_contains("Open recent").click();
    window.run_ok();
    let offered = |name: &str| window.query_by_role_and_label(Role::Button, name).is_some();
    assert!(offered("second.suit.json"));
    assert!(!offered("first.suit.json"));
}

#[test]
fn unsaved_work_left_by_a_crash_is_offered_back() {
    let folder = scratch("recovery");
    // A Suit that edits a deck and then ends without closing: its keeper goes, as the
    // end of a process would take it, and leaves its copy.
    {
        let mut keeper = suit_engine::recovery::Keeper::start(&folder).unwrap();
        let mut lost = Session::blank();
        lost.save_as(&folder.join("lecture.suit.json")).unwrap();
        lost.add_object("Circle").unwrap();
        keeper.write(&lost);
        let file = keeper.file().to_path_buf();
        for _ in 0..500 {
            if file.exists() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    }
    let mut window = Harness::builder()
        .with_size(egui::vec2(1480.0, 920.0))
        .with_max_steps(40)
        .build_ui_state(
            |ui, app: &mut SuitApp| app.show(ui),
            SuitApp::new(Session::sample(), None).recovering_in(folder.clone()),
        );
    window.run_ok();
    assert!(window.query_by_label("lecture.suit.json").is_some());
    assert!(window.query_by_label_contains("1 slide").is_some());
    press(&mut window, "Restore");
    let session = &window.state().session;
    assert_eq!(
        session.path.as_deref(),
        Some(folder.join("lecture.suit.json").as_path())
    );
    assert!(
        session.is_dirty(),
        "what was restored still has to be saved"
    );
    assert_eq!(headlines(&window), ["New circle (Circle)", "Create circle"]);
    assert!(
        window.query_by_label("Restore").is_none(),
        "the window has gone"
    );
    // Nothing more is offered next time: the copy is this Suit's own now.
    assert!(suit_engine::recovery::left_behind(&folder).is_empty());
}

#[test]
fn a_matrix_is_applied_to_the_whole_slide_and_changed_once() {
    let mut window = open(Session::blank());
    press(&mut window, "Circle");
    press(&mut window, "Square");
    menu(&mut window, "More steps", "Apply a matrix to the slide");
    assert_eq!(
        headlines(&window).last().unwrap(),
        "Change circle: transform_by + Change square: transform_by"
    );
    assert!(
        window
            .query_by_label("2 objects move by one matrix")
            .is_some()
    );
    assert!(
        window
            .query_by_label("determinant 1: areas stay as they are")
            .is_some()
    );
    // The matrix is changed in one place, for both: its first number is dragged.
    let first = window
        .get_all(By::new().role(Role::SpinButton))
        .next()
        .expect("the matrix's first number")
        .rect();
    window.hover_at(first.center());
    window.drag_at(first.center());
    window.hover_at(first.center() + egui::vec2(60.0, 0.0));
    window.drop_at(first.center() + egui::vec2(60.0, 0.0));
    window.run_ok();
    let session = &window.state().session;
    let suit_core::Command::Play { anims } = &session.selected().unwrap().item else {
        panic!("an animation");
    };
    let matrices: Vec<_> = anims
        .iter()
        .map(|anim| match &anim.item {
            suit_core::Anim::Animate { calls, .. } => suit_engine::matrix_of(&calls[0]),
            _ => None,
        })
        .collect();
    assert_eq!(matrices[0], matrices[1], "both move by the same matrix");
    assert_ne!(matrices[0], Some([1.0, 1.0, 0.0, 1.0]), "it was changed");
}

#[test]
fn the_step_buttons_take_two_rows_at_the_usual_size() {
    let mut window = open(Session::blank());
    // With an object to act on there is one button more, for the other animations.
    press(&mut window, "Circle");
    let mut rows: Vec<i32> = [
        "Animate",
        "Change",
        "Show",
        "Hide",
        "Pause",
        "More steps",
        "Delete",
    ]
    .iter()
    .map(|label| {
        window
            .get_by_role_and_label(Role::Button, label)
            .rect()
            .top() as i32
    })
    .collect();
    rows.dedup();
    assert_eq!(rows.len(), 2, "{rows:?}");
}

#[test]
fn the_slides_panel_narrows_to_its_least_width_and_no_further() {
    let mut window = open(Session::sample());
    let id = egui::Id::new("slides");
    let mut state = egui::PanelState::load(&window.ctx, id).expect("the slides panel");
    // As it would be if it had been dragged to next to nothing.
    state.outer_rect.set_width(40.0);
    window.ctx.data_mut(|data| data.insert_persisted(id, state));
    for _ in 0..4 {
        window.step();
    }
    let width = egui::PanelState::load(&window.ctx, id).unwrap().size().x;
    // The least width in `lib.rs`: below it, the buttons above the slides do not fit.
    assert_eq!(width, 196.0);
}

/// Replaces what is in the field called `label`, where words beside it say the same.
fn retype_field(window: &mut Window, label: &str, text: &str) {
    window.get_by_role_and_label(Role::TextInput, label).click();
    window.run_ok();
    window.key_combination_modifiers(Modifiers::COMMAND, &[Key::A]);
    window
        .get_by_role_and_label(Role::TextInput, label)
        .type_text(text);
    window.run_ok();
}

/// The window, with a library of the person's own in `folder`.
fn open_keeping_library(session: Session, folder: &Path) -> Window {
    let app = SuitApp::new(session, None).keeping_library_in(folder.to_path_buf());
    let mut window = Harness::builder()
        .with_size(egui::vec2(1480.0, 920.0))
        .with_max_steps(40)
        .build_ui_state(|ui, app: &mut SuitApp| app.show(ui), app);
    window.run_ok();
    window
}

#[test]
fn a_piece_from_the_library_lands_on_the_slide() {
    let mut window = open(Session::blank());
    press(&mut window, "Library");
    retype(&mut window, "Search the library", "binary tree");
    press(&mut window, "Put on this slide");
    let made = headlines(&window);
    assert!(made.iter().any(|step| step.contains("tree")), "{made:?}");
    assert!(
        window.state().session.problems().next().is_none(),
        "the piece checks"
    );
    assert_eq!(
        window.state().session.can_undo(),
        Some("Add Searching a binary tree")
    );
    // The library has closed: the plain keys are the window's again.
    assert!(window.query_by_label("Search the library").is_none());
}

#[test]
fn a_template_starts_a_new_deck() {
    let mut window = open(Session::blank());
    menu(&mut window, "Menu", "New from a template…");
    retype(&mut window, "Search the library", "algorithm");
    press(&mut window, "Start a deck");
    let session = &window.state().session;
    assert_eq!(session.deck.slides.len(), 4);
    assert_eq!(session.deck.slides[0].title, "The problem");
    assert_eq!(session.path, None, "a new deck, not the template's file");
    assert!(!session.is_dirty());
}

#[test]
fn a_slide_is_kept_in_the_library_and_found_there_again() {
    let folder = scratch("library");
    let mut window = open_keeping_library(Session::blank(), &folder);
    press(&mut window, "Circle");
    press(&mut window, "Library");
    press(&mut window, "Keep this slide…");
    retype_field(&mut window, "Name", "My circle");
    retype_field(&mut window, "Family", "Shapes");
    press(&mut window, "Keep");
    assert!(folder.join("Shapes").join("My circle.suit.json").exists());
    retype(&mut window, "Search the library", "my circle");
    press(&mut window, "Shapes");
    press(&mut window, "Put on this slide");
    let made = headlines(&window);
    assert!(
        made.iter().any(|step| step.contains("circle 2")),
        "{made:?}"
    );
}

#[test]
fn the_command_search_puts_a_piece_on_the_slide() {
    let mut window = open(Session::blank());
    window.key_combination_modifiers(Modifiers::COMMAND, &[Key::K]);
    window.run_ok();
    window
        .get_by_role_and_label(Role::TextInput, "Find tools and commands")
        .type_text("riemann sums");
    window.run_ok();
    window.key_press(Key::Enter);
    window.run_ok();
    let made = headlines(&window);
    assert!(
        made.iter().any(|step| step.contains("(Riemann)")),
        "{made:?}"
    );
}

/// A release newer than any Suit, with a setup program for Windows of 300 MB.
fn newer_release() -> suit_update::Release {
    suit_update::Release {
        version: suit_update::Version(9, 0, 0),
        page: "https://github.com/M-Akram-H/Suit/releases/tag/v9.0.0".to_owned(),
        notes: String::new(),
        files: vec![suit_update::File {
            name: "Suit-9.0.0-Setup.exe".to_owned(),
            url: "https://example.invalid/setup.exe".to_owned(),
            size: 300 << 20,
            sha256: None,
        }],
    }
}

fn open_app(app: SuitApp) -> Window {
    let mut window = Harness::builder()
        .with_size(egui::vec2(1480.0, 920.0))
        .with_max_steps(40)
        .build_ui_state(|ui, app: &mut SuitApp| app.show(ui), app);
    window.run_ok();
    window
}

#[test]
fn a_newer_suit_is_offered_and_can_be_put_off() {
    let running = suit_update::Version::running();
    let windows = suit_update::Install::Windows {
        folder: PathBuf::from("C:/Suit"),
    };
    let app = SuitApp::new(Session::blank(), None).with_update_offered(newer_release(), windows);
    let mut window = open_app(app);
    window.get_by_label(&format!("Suit 9.0.0 is available. This is {running}."));
    window.get_by_label("What's new");
    window.get_by_role_and_label(Role::Button, "Download and install (300 MB)");

    press(&mut window, "Not now");
    assert!(
        window
            .query_by_label_contains("Suit 9.0.0 is available")
            .is_none(),
        "the strip is gone until Suit is next started"
    );
}

#[test]
fn a_website_is_locked_with_a_password_typed_twice() {
    let folder = scratch("locked-website");
    let mut session = Session::sample();
    session.save_as(&folder.join("talk.suit.json")).unwrap();
    let mut window = open(session);
    menu(&mut window, "Menu", "Export website…");
    // The Export of the window, not that of the bar's modes.
    let export_disabled = |window: &Window| {
        let buttons: Vec<_> = window
            .get_all_by_role_and_label(Role::Button, "Export")
            .collect();
        buttons.last().unwrap().accesskit_node().is_disabled()
    };
    assert!(
        !export_disabled(&window),
        "no password, nothing to wait for"
    );
    window.get_by_label("Lock it with a password").click();
    window.run_ok();
    assert!(export_disabled(&window), "a password is wanted");
    window.get_by_label("Password").click();
    window.run_ok();
    window.get_by_label("Password").type_text("secret");
    window.run_ok();
    window.get_by_label("Again").click();
    window.run_ok();
    window.get_by_label("Again").type_text("secrets");
    window.run_ok();
    window.get_by_label("Type the same password twice: they differ.");
    assert!(export_disabled(&window));
    retype(&mut window, "Again", "secret");
    assert!(window.query_by_label_contains("they differ").is_none());
    window.get_by_label_contains("A short password can be found by trying many");
    assert!(!export_disabled(&window));
    retype(&mut window, "Password", "correct horse battery staple");
    retype(&mut window, "Again", "correct horse battery staple");
    assert!(window.query_by_label_contains("A short password").is_none());
    assert!(!export_disabled(&window));
    // What is typed is not shown.
    assert!(window.query_by_label_contains("battery").is_none());
    assert_eq!(
        window.get_by_label("Password").value().as_deref(),
        Some("••••••••••••••••••••••••••••")
    );
}

#[test]
fn a_suit_that_cannot_update_itself_offers_the_download_page() {
    let app = SuitApp::new(Session::blank(), None)
        .with_update_offered(newer_release(), suit_update::Install::ByHand);
    let window = open_app(app);
    window.get_by_role_and_label(Role::Button, "Download page");
    assert!(
        window
            .query_by_label_contains("Download and install")
            .is_none()
    );
}

#[test]
fn an_update_waits_for_unsaved_changes() {
    let mut session = Session::blank();
    session.add_object("Circle").unwrap();
    assert!(session.is_dirty());
    // Downloaded already; a Suit not installed by an installer cannot install it, which
    // shows what happens when installing fails.
    let app = SuitApp::new(session, None).with_update_downloaded(
        newer_release(),
        suit_update::Install::ByHand,
        PathBuf::from("/nowhere/Suit-9.0.0-Setup.exe"),
    );
    let mut window = open_app(app);
    press(&mut window, "Restart and install");
    window.get_by_label("This deck has changes that are not saved.");
    press(&mut window, "Keep editing");
    window.get_by_role_and_label(Role::Button, "Restart and install");

    press(&mut window, "Restart and install");
    press(&mut window, "Throw them away");
    for _ in 0..20 {
        window.step();
        if window
            .query_by_label_contains("The update did not work")
            .is_some()
        {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    window.get_by_label_contains("The update did not work.");
    window.get_by_label("Download it by hand");
    assert!(
        window.state().session.is_dirty(),
        "Suit stays open, with the deck as it was"
    );
}

/// The window drawn only when it asks to be, as on a screen, and with no input at all.
#[test]
fn a_slide_that_moves_on_by_itself_needs_no_input() {
    let mut session = Session::blank();
    session.add_object("Circle");
    session.add_slide();
    session.insert_step(Command::Wait {
        duration: Time::from_secs(0.5),
    });
    session.select(0, None);
    session.edit_slide(|slide| slide.config.auto_next = true);
    session.install_recording_for(0, recording(30));
    session.install_recording_for(1, recording(30));
    let mut window = Harness::builder()
        .with_size(egui::vec2(1480.0, 920.0))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(400)
        .build_ui_state(
            |ui, app: &mut SuitApp| app.show(ui),
            SuitApp::new(session, None),
        );
    window.run_ok();
    window
        .get_by_role_and_label(Role::Button, "Present")
        .click();
    window.step();
    assert!(window.state().is_presenting());
    let mut seen = Vec::new();
    for _ in 0..2000 {
        window.step();
        seen.push(window.state().presenting());
        let wait = window.output().viewport_output[&ViewportId::ROOT].repaint_delay;
        if wait > std::time::Duration::from_secs(5) {
            break;
        }
    }
    assert_eq!(seen.last(), Some(&Some((1, Some(29)))), "it stopped short");
}

/// Gives the window an order, as a Mac's menus do.
fn order(window: &mut Window, order: Order) {
    let ctx = window.ctx.clone();
    window.state_mut().obey(order, &ctx);
    window.run_ok();
}

#[test]
fn an_order_does_what_its_button_does() {
    let mut window = open(Session::sample());
    order(&mut window, Order::Show(Mode::Export));
    assert_eq!(window.state().standing().mode, Mode::Export);
    order(&mut window, Order::New);
    assert!(headlines(&window).is_empty(), "a new deck is open");
}

#[test]
fn an_order_waits_behind_a_question() {
    let mut window = open(Session::blank());
    press(&mut window, "Circle");
    // The deck has unsaved changes, so a new one is asked about first.
    order(&mut window, Order::New);
    assert!(window.state().standing().asking);
    order(&mut window, Order::Show(Mode::Export));
    order(&mut window, Order::DeleteStep);
    assert_eq!(window.state().standing().mode, Mode::Build);
    assert_eq!(headlines(&window).len(), 2);
}

#[test]
fn a_recent_deck_is_opened_by_its_order() {
    let folder = std::env::temp_dir().join(format!("suit-orders-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    let deck = folder.join("kept.suit.json");
    let mut kept = Session::sample();
    kept.save_as(&deck).unwrap();
    let list = folder.join("recent.json");
    let app = SuitApp::new(kept, None).remembering_decks_in(list.clone());
    assert_eq!(app.standing().recent, Some(vec![deck.clone()]));

    let app = SuitApp::new(Session::blank(), None).remembering_decks_in(list);
    let mut window = Harness::builder()
        .with_size(egui::vec2(1480.0, 920.0))
        .with_max_steps(40)
        .build_ui_state(|ui, app: &mut SuitApp| app.show(ui), app);
    window.run_ok();
    order(&mut window, Order::OpenRecent(deck.clone()));
    assert_eq!(window.state().session.path, Some(deck));
    let _ = fs::remove_dir_all(&folder);
}
