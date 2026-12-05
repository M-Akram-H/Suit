//! The engine without a preview: edits, selection and the undo history.

use suit_core::{Anim, Call, Command, Expr, Object, Place, SlideContent, Time};
use suit_engine::Session;

fn codes(session: &Session) -> Vec<&'static str> {
    session.checked.diagnostics.iter().map(|d| d.code).collect()
}

fn headlines(session: &Session) -> Vec<String> {
    let pretty = suit_codegen::pretty::Pretty {
        deck: &session.deck,
        sig: &session.sig,
    };
    session
        .steps()
        .iter()
        .map(|node| pretty.headline(&node.item))
        .collect()
}

#[test]
fn a_blank_deck_has_one_empty_slide() {
    let session = Session::blank();
    assert_eq!(session.deck.slides.len(), 1);
    assert_eq!(codes(&session), ["empty-slide"]);
    assert!(!session.is_dirty());
    assert_eq!(session.can_undo(), None);
}

#[test]
fn adding_an_object_makes_it_and_brings_it_in() {
    let mut session = Session::blank();
    let circle = session.add_object("Circle").unwrap();
    assert_eq!(
        headlines(&session),
        ["New circle (Circle)", "Create circle"]
    );
    assert_eq!(
        session.step,
        Some(1),
        "the entrance is selected, so the canvas shows the object"
    );
    assert_eq!(codes(&session), [] as [&str; 0]);
    assert!(session.is_dirty());

    // Text is written rather than drawn, an image can only fade in, and names stay unique.
    session.add_object("Text").unwrap();
    session.add_object("Circle").unwrap();
    assert_eq!(
        headlines(&session)[2..],
        [
            "New text (Text)",
            "Write text",
            "New circle 2 (Circle)",
            "Create circle 2"
        ]
    );
    assert_eq!(codes(&session), [] as [&str; 0]);
    assert_eq!(session.creation(circle), Some((0, 0)));

    // Each addition is one undo step, however many steps it made.
    session.undo();
    session.undo();
    assert_eq!(headlines(&session).len(), 2);
    session.redo();
    assert_eq!(headlines(&session).len(), 4);
    assert_eq!(session.can_undo(), Some("Add object"));
}

#[test]
fn objects_are_inserted_after_the_selected_step() {
    let mut session = Session::blank();
    session.add_object("Circle");
    session.select(0, None);
    session.add_object("Square");
    assert_eq!(
        headlines(&session),
        [
            "New square (Square)",
            "Create square",
            "New circle (Circle)",
            "Create circle"
        ]
    );
}

#[test]
fn steps_can_be_added_moved_and_deleted() {
    let mut session = Session::blank();
    let circle = Place::var(session.add_object("Circle").unwrap());
    session.insert_step(Command::Wait {
        duration: Time::from_secs(0.5),
    });
    let indicate = Anim::prim("Indicate").arg("mobject", &circle);
    session.insert_step(Command::Play {
        anims: vec![suit_core::Node::unset(indicate)],
    });
    assert_eq!(headlines(&session)[2..], ["Pause 0.5 s", "Indicate circle"]);
    assert_eq!(session.step, Some(3));

    session.move_step(false);
    assert_eq!(headlines(&session)[2..], ["Indicate circle", "Pause 0.5 s"]);
    assert_eq!(session.step, Some(2), "the selection follows the step");
    session.move_step(false);
    session.move_step(false);
    session.move_step(false);
    assert_eq!(session.step, Some(0), "and stops at the top");
    // Indicating the circle before it exists is a mistake the checker reports.
    assert_eq!(codes(&session), ["unknown"]);

    session.delete_step();
    assert_eq!(session.step, None);
    assert_eq!(
        headlines(&session),
        ["New circle (Circle)", "Create circle", "Pause 0.5 s"]
    );
    assert_eq!(codes(&session), [] as [&str; 0]);
}

#[test]
fn rapid_changes_to_one_step_are_one_undo_step() {
    let mut session = Session::blank();
    session.add_object("Circle");
    let id = session.steps()[0].id;
    let var = session.creation_var(0);
    for radius in [1.2, 1.4, 1.6] {
        let object = Object::new("Circle").arg("radius", radius);
        let command = Command::LetObject {
            var,
            value: suit_core::Node::unset(object),
        };
        session.replace_step(id, command);
    }
    assert_eq!(
        session.steps()[0].id,
        id,
        "a changed step keeps its identity"
    );
    let pretty = suit_codegen::pretty::Pretty {
        deck: &session.deck,
        sig: &session.sig,
    };
    assert_eq!(
        pretty.command(&session.steps()[0].item),
        "circle = Circle(radius = 1.6)"
    );

    session.undo();
    let pretty = suit_codegen::pretty::Pretty {
        deck: &session.deck,
        sig: &session.sig,
    };
    assert_eq!(
        pretty.command(&session.steps()[0].item),
        "circle = Circle()"
    );
    assert_eq!(session.can_undo(), Some("Add object"));
}

#[test]
fn dragging_at_creation_replaces_the_placement() {
    let mut session = Session::blank();
    let title = session.add_object("Text").unwrap();
    let circle = session.add_object("Circle").unwrap();
    let (_, step) = session.creation(circle).unwrap();
    let id = session.steps()[step].id;
    let below = Call::new("next_to")
        .arg("mobject_or_point", &Place::var(title))
        .arg("direction", Expr::konst("DOWN"));
    let object = Object::new("Circle")
        .then(Call::new("scale").arg("scale_factor", 0.5))
        .then(below);
    session.replace_step(
        id,
        Command::LetObject {
            var: circle,
            value: suit_core::Node::unset(object),
        },
    );

    assert!(session.place_at_creation(circle, [2.004, -1.5]));
    let pretty = suit_codegen::pretty::Pretty {
        deck: &session.deck,
        sig: &session.sig,
    };
    // The scaling stays; where it was put is replaced, rounded to hundredths.
    assert_eq!(
        pretty.command(&session.steps()[step].item),
        "circle = Circle().scale(0.5).move_to((2.0, -1.5))"
    );
    assert!(session.place_at_creation(circle, [0.0, 3.0]));
    let pretty = suit_codegen::pretty::Pretty {
        deck: &session.deck,
        sig: &session.sig,
    };
    assert_eq!(
        pretty.command(&session.steps()[step].item),
        "circle = Circle().scale(0.5).move_to((0.0, 3.0))"
    );
    assert_eq!(codes(&session), [] as [&str; 0]);
}

#[test]
fn a_later_move_is_a_step_of_its_own() {
    let mut session = Session::blank();
    let circle = session.add_object("Circle").unwrap();
    session.insert_move(circle, [1.0, 1.0], true);
    session.insert_move(circle, [0.0, 0.0], false);
    assert_eq!(
        headlines(&session)[2..],
        ["Change circle: move_to", "Change circle: move_to"]
    );
    let frames = |step: usize| session.checked.notes[&session.steps()[step].id].frames;
    assert_eq!(
        (frames(2), frames(3)),
        (60, 0),
        "gliding takes a second, jumping no time"
    );
    assert_eq!(codes(&session), [] as [&str; 0]);
}

#[test]
fn slides_can_be_added_moved_and_deleted() {
    let mut session = Session::blank();
    session.add_object("Circle");
    session.add_slide();
    assert_eq!((session.slide, session.step), (1, None));
    session.edit_slide(|slide| slide.title = "Second".to_owned());
    session.edit_slide(|slide| slide.config.looping = true);
    let titles = |session: &Session| -> Vec<String> {
        session
            .deck
            .slides
            .iter()
            .map(|slide| slide.title.clone())
            .collect()
    };
    assert_eq!(titles(&session), ["Slide 1", "Second"]);

    session.move_slide(false);
    assert_eq!(titles(&session), ["Second", "Slide 1"]);
    assert_eq!(session.slide, 0);
    session.move_slide(false);
    assert_eq!(session.slide, 0, "the first slide cannot move earlier");

    session.delete_slide();
    assert_eq!(titles(&session), ["Slide 1"]);
    session.delete_slide();
    assert_eq!(titles(&session), ["Slide 1"], "the last slide stays");

    // Title and loop setting were changed in one go, so one undo takes both back.
    session.undo();
    session.undo();
    session.undo();
    assert_eq!(titles(&session), ["Slide 1", "Slide 2"]);
    assert!(
        matches!(&session.deck.slides[1].content, SlideContent::Blueprint(b) if b.body.is_empty())
    );
}

#[test]
fn objects_at_the_selection() {
    let mut session = Session::blank();
    let circle = session.add_object("Circle").unwrap();
    let on = |session: &Session| -> Vec<bool> {
        session
            .objects()
            .iter()
            .map(|o| o.state == suit_check::State::Is(suit_core::Presence::On))
            .collect()
    };
    assert_eq!(on(&session), [true]);
    session.select(0, Some(0));
    assert_eq!(on(&session), [false], "made, but not yet on the slide");
    assert_eq!(session.objects()[0].var, circle);
    session.select(0, None);
    assert_eq!(
        on(&session),
        [] as [bool; 0],
        "nothing exists when the slide starts"
    );
}

#[test]
fn saving_and_opening_round_trips() {
    let mut session = Session::blank();
    session.add_object("Star");
    assert_eq!(session.save(), Err("This deck has no file yet.".to_owned()));
    let path = std::env::temp_dir().join(format!("suit-test-{}.suit.json", std::process::id()));
    session.save_as(&path).unwrap();
    assert!(!session.is_dirty());
    session.rename(session.creation_var(0), "sun");
    assert!(session.is_dirty());
    session.save().unwrap();

    let opened = Session::open(&path).unwrap();
    std::fs::remove_file(&path).unwrap();
    assert_eq!(opened.deck, session.deck);
    assert_eq!(headlines(&opened), ["New sun (Star)", "Create sun"]);
    assert_eq!(opened.title(), path.file_name().unwrap().to_string_lossy());
}

#[test]
fn the_sample_deck_is_sound() {
    let session = Session::sample();
    assert_eq!(session.deck.slides.len(), 6);
    assert_eq!(codes(&session), [] as [&str; 0]);
}

/// The variable made by step `step` of the first slide.
trait CreationVar {
    fn creation_var(&self, step: usize) -> suit_core::VarId;
}

impl CreationVar for Session {
    fn creation_var(&self, step: usize) -> suit_core::VarId {
        match &self.steps()[step].item {
            Command::LetObject { var, .. } => *var,
            other => panic!("step {step} makes no object: {other:?}"),
        }
    }
}

#[test]
fn every_object_in_the_catalogue_can_be_added() {
    let kinds: Vec<String> = Session::blank()
        .sig
        .ctors
        .keys()
        .map(|ctor| ctor.to_string())
        // A picture needs a file, and is added by another way.
        .filter(|ctor| ctor != "ImageMobject")
        .collect();
    assert!(kinds.len() >= 29);
    for ctor in &kinds {
        let mut session = Session::blank();
        // Something to put a brace under, a graph for a tangent to touch, axes to label,
        // two lines to mark the angle between, and code for a highlight to light up.
        session.add_object("Circle").unwrap();
        session.add_object("Axes").unwrap();
        session.add_object("Plot").unwrap();
        session.add_object("Line").unwrap();
        session.add_object("Arrow").unwrap();
        session.add_object("Listing").unwrap();
        let added = session.add_object(ctor);
        assert!(added.is_some(), "{ctor} was not added");
        assert_eq!(session.checked.diagnostics, [], "{ctor}");
    }
    // A brace goes around something; with nothing there, none is made.
    let mut empty = Session::blank();
    assert_eq!(empty.add_object("Brace"), None);
    assert!(empty.steps().is_empty());
}

#[test]
fn a_graph_gets_a_parameter_of_its_own() {
    let mut session = Session::blank();
    session.add_object("FunctionGraph").unwrap();
    session.add_object("FunctionGraph").unwrap();
    let params: Vec<suit_core::VarId> = session
        .steps()
        .iter()
        .filter_map(|node| match &node.item {
            Command::LetObject { value, .. } => match &value.item {
                Object::New { args, .. } => args.iter().find_map(|(_, arg)| match arg {
                    suit_core::Arg::Fun { param, body } => {
                        assert_eq!(**body, Expr::call("sin", vec![Expr::Var(*param)]));
                        Some(*param)
                    }
                    _ => None,
                }),
                _ => None,
            },
            _ => None,
        })
        .collect();
    assert_eq!(params.len(), 2);
    assert_ne!(params[0], params[1]);
    assert!(params.iter().all(|param| session.name(*param) == "x"));
}

#[test]
fn objects_are_grouped_copied_and_given_values() {
    let mut session = Session::blank();
    let circle = session.add_object("Circle").unwrap();
    let square = session.add_object("Square").unwrap();
    assert!(session.grouped().is_empty());

    let group = session.add_group(&[circle, square]).unwrap();
    assert_eq!(session.name(group), "group");
    assert_eq!(session.checked.diagnostics, []);
    assert_eq!(session.grouped(), [circle, square].into());
    let Some(Command::LetObject { value, .. }) = session.selected().map(|node| &node.item) else {
        panic!("the group's step is selected");
    };
    assert!(matches!(&value.item, Object::Group { vector: true, items } if items.len() == 2));
    // Before the group is made, its members are free.
    session.select(0, Some(0));
    assert!(session.grouped().is_empty());
    session.step_selection(true);

    session.select(0, Some(session.steps().len() - 1));
    let copy = session.duplicate(group).unwrap();
    assert_eq!(session.name(copy), "group copy");
    assert_eq!(session.checked.diagnostics, []);

    assert!(session.values_before().is_empty());
    let value = session.add_value().unwrap();
    assert_eq!(session.name(value), "value");
    assert!(
        session.values_before().is_empty(),
        "not before its own step"
    );
    session.add_object("Dot");
    assert_eq!(session.values_before(), [value]);
    assert_eq!(session.checked.diagnostics, []);
}

#[test]
fn a_tangent_touches_a_graph_and_goes_along_it() {
    let text = |session: &Session, step: usize| {
        let pretty = suit_codegen::pretty::Pretty {
            deck: &session.deck,
            sig: &session.sig,
        };
        pretty.command(&session.steps()[step].item)
    };
    let mut session = Session::blank();
    assert_eq!(session.add_object("Tangent"), None, "nothing to touch");
    session.add_object("Circle").unwrap();
    assert_eq!(
        session.add_object("Tangent"),
        None,
        "a circle is not a graph"
    );

    session.add_object("Plot").unwrap();
    let tangent = session.add_object("Tangent").unwrap();
    assert_eq!(
        headlines(&session)[4..],
        ["New tangent (Tangent)", "Create tangent"]
    );
    assert_eq!(
        text(&session, 4),
        "tangent = Tangent(graph, dot = true, at = 1.0)"
    );
    assert_eq!(session.checked.diagnostics, []);

    // Dragged where it is made, it is put elsewhere along the graph, not off it.
    assert!(session.place_at_creation(tangent, [2.5, 9.0]));
    assert_eq!(
        text(&session, 4),
        "tangent = Tangent(graph, dot = true, at = 2.5)"
    );
    // Dragged later, it glides there along the graph, or jumps.
    session.insert_move(tangent, [-1.0, 0.3], true);
    assert_eq!(text(&session, 6), "play(Glide(tangent, -1.0))");
    session.insert_move(tangent, [0.5, 0.0], false);
    assert_eq!(text(&session, 7), "tangent.touch(0.5)");
    assert_eq!(session.checked.diagnostics, []);

    // How steep the graph is where it touches is a number like any other: a number on
    // the slide can keep showing it.
    let number = session.add_object("DecimalNumber").unwrap();
    let slope = Expr::Query {
        target: Place::var(tangent),
        query: "slope".into(),
        args: Vec::new(),
    };
    session.insert_step(Command::Attach {
        target: Place::var(number),
        updater: suit_core::Updater::Always(Call::new("set_value").arg("number", slope)),
    });
    assert_eq!(
        text(&session, 10),
        "always number.set_value(number = tangent.slope)"
    );
    assert_eq!(session.checked.diagnostics, []);
}

#[test]
fn a_pasted_step_makes_an_object_of_its_own() {
    let mut session = Session::blank();
    let circle = session.add_object("Circle").unwrap();
    session.select(0, Some(0));
    let making = session.copy_step().unwrap();
    session.select(0, Some(1));
    let entrance = session.copy_step().unwrap();

    // The step that makes the circle, pasted, makes a second circle.
    session.paste_step(&making).unwrap();
    assert_eq!(
        headlines(&session),
        [
            "New circle (Circle)",
            "Create circle",
            "New circle 2 (Circle)"
        ]
    );
    assert_eq!(session.step, Some(2), "the pasted step is selected");
    assert_eq!(codes(&session), [] as [&str; 0]);
    let ids: Vec<_> = session.steps().iter().flat_map(|node| node.ids()).collect();
    let unique: std::collections::BTreeSet<_> = ids.iter().collect();
    assert_eq!(ids.len(), unique.len(), "no id is used twice");

    // A step that only uses the circle, pasted, uses the same circle: which is on the
    // slide already, and the checker says so.
    session.paste_step(&entrance).unwrap();
    assert_eq!(headlines(&session)[3], "Create circle");
    assert_eq!(codes(&session), ["presence"]);
    session.undo();
    assert_eq!(headlines(&session).len(), 3);

    // A copy of a copy takes the next free number, not a number after the number.
    session.select(0, Some(2));
    let second = session.copy_step().unwrap();
    session.paste_step(&second).unwrap();
    assert_eq!(headlines(&session)[3], "New circle 3 (Circle)");
    assert_eq!(session.name(circle), "circle");
}

#[test]
fn a_duplicated_slide_makes_its_objects_anew_and_uses_them() {
    let mut session = Session::blank();
    session.add_object("Circle").unwrap();
    session.add_object("Text").unwrap();
    let before = headlines(&session);
    session.edit_slide(|slide| slide.title = "Shapes".to_owned());
    session.duplicate_slide();

    assert_eq!(session.deck.slides.len(), 2);
    assert_eq!((session.slide, session.step), (1, None));
    assert_eq!(session.deck.slides[1].title, "Shapes copy");
    assert_eq!(
        headlines(&session),
        [
            "New circle 2 (Circle)",
            "Create circle 2",
            "New text 2 (Text)",
            "Write text 2"
        ],
        "the copy's steps make and use the copy's own objects"
    );
    assert_eq!(codes(&session), [] as [&str; 0]);
    session.select(0, None);
    assert_eq!(headlines(&session), before, "the slide itself is as it was");
    let ids: Vec<_> = (0..2)
        .flat_map(|slide| session.steps_of(slide).iter().flat_map(|node| node.ids()))
        .collect();
    let unique: std::collections::BTreeSet<_> = ids.iter().collect();
    assert_eq!(ids.len(), unique.len(), "no id is used twice");

    session.undo();
    assert_eq!(session.deck.slides.len(), 1);
}

#[test]
fn clearing_the_slide_fades_out_what_is_on_it() {
    let mut session = Session::blank();
    assert_eq!(session.clear_slide(), None, "nothing is on an empty slide");
    let circle = session.add_object("Circle").unwrap();
    let text = session.add_object("Text").unwrap();
    // A third object that was made and never brought in is not on the slide.
    session.add_object("Square").unwrap();
    session.delete_step();
    assert_eq!(session.on_the_slide(), [circle, text]);

    session.clear_slide().unwrap();
    assert_eq!(
        headlines(&session).last().unwrap(),
        "FadeOut circle + FadeOut text"
    );
    assert_eq!(codes(&session), [] as [&str; 0]);
    assert!(session.on_the_slide().is_empty());
    assert_eq!(
        session.clear_slide(),
        None,
        "and then there is nothing left"
    );

    // A group goes as one.
    let mut session = Session::blank();
    let circle = session.add_object("Circle").unwrap();
    let square = session.add_object("Square").unwrap();
    let group = session.add_group(&[circle, square]).unwrap();
    assert_eq!(session.on_the_slide(), [group]);
    session.clear_slide().unwrap();
    assert_eq!(codes(&session), [] as [&str; 0]);
}

#[test]
fn the_decks_settings_are_changed_and_taken_back() {
    let mut session = Session::blank();
    session.add_object("Circle").unwrap();
    let frames = session.checked.slides[0].frames;
    session.edit_config(|config| {
        (config.width, config.height, config.fps) = (1280, 720, 30);
    });
    assert_eq!(session.deck.config.fps, 30);
    assert_eq!(
        session.checked.slides[0].frames * 2,
        frames,
        "half the frames a second is half the frames"
    );
    assert!(session.is_dirty());
    session.undo();
    assert_eq!(
        (session.deck.config.width, session.deck.config.fps),
        (1920, 60)
    );
}

#[test]
fn the_maths_objects_are_made_ready_to_use() {
    let mut session = Session::blank();
    for ctor in [
        "Vector",
        "BulletedList",
        "Title",
        "BarChart",
        "Matrix",
        "Table",
    ] {
        session
            .add_object(ctor)
            .unwrap_or_else(|| panic!("{ctor} is made"));
    }
    assert_eq!(codes(&session), [] as [&str; 0]);
    let made: Vec<String> = headlines(&session)
        .into_iter()
        .filter(|line| line.starts_with("New"))
        .collect();
    assert_eq!(
        made,
        [
            "New vector (Vector)",
            "New list (BulletedList)",
            "New title (Title)",
            "New bar chart (BarChart)",
            "New matrix (Matrix)",
            "New table (Table)"
        ]
    );

    // An area is under a graph, and labels are of axes: without them there is none.
    let mut session = Session::blank();
    assert_eq!(session.add_object("Area"), None);
    assert_eq!(session.add_object("AxisLabels"), None);
    session.add_object("Axes").unwrap();
    session.add_object("Plot").unwrap();
    session.add_object("Area").unwrap();
    session.add_object("AxisLabels").unwrap();
    assert_eq!(codes(&session), [] as [&str; 0]);

    // An angle is between two lines: the older is the first.
    let mut session = Session::blank();
    session.add_object("Line").unwrap();
    assert_eq!(session.add_object("Angle"), None, "one line is not enough");
    session.add_object("Arrow").unwrap();
    let angle = session.add_object("Angle").unwrap();
    session.add_object("RightAngle").unwrap();
    assert_eq!(codes(&session), [] as [&str; 0]);
    let pretty = suit_codegen::pretty::Pretty {
        deck: &session.deck,
        sig: &session.sig,
    };
    let (slide, step) = session.creation(angle).unwrap();
    let making = pretty.command(&session.steps_of(slide)[step].item);
    assert!(making.contains("Angle(line, arrow"), "{making}");
}

#[test]
fn a_matrix_moves_everything_on_the_slide_at_once() {
    let mut session = Session::blank();
    assert_eq!(session.transform_slide([1.0, 1.0, 0.0, 1.0]), None);
    session.add_object("Circle").unwrap();
    session.add_object("Square").unwrap();
    session.transform_slide([0.0, -1.0, 1.0, 0.0]).unwrap();
    let last = headlines(&session).last().unwrap().clone();
    assert_eq!(
        last,
        "Change circle: transform_by + Change square: transform_by"
    );
    assert_eq!(codes(&session), [] as [&str; 0]);
    let Command::Play { anims } = &session.selected().unwrap().item else {
        panic!("an animation");
    };
    let Anim::Animate { calls, .. } = &anims[0].item else {
        panic!("an animated change");
    };
    assert_eq!(
        suit_engine::matrix_of(&calls[0]),
        Some([0.0, -1.0, 1.0, 0.0])
    );
    assert_eq!(
        suit_engine::matrix_in_words([0.0, -1.0, 1.0, 0.0]),
        "determinant 1: areas stay as they are"
    );
    assert_eq!(
        suit_engine::matrix_in_words([1.0, 0.0, 0.0, -2.0]),
        "determinant -2: it flips the plane over, and areas are 2 times as large"
    );
    assert!(suit_engine::matrix_in_words([1.0, 2.0, 2.0, 4.0]).contains("cannot be undone"));
}
