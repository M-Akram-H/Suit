//! The maths objects, run in real Manim, so ignored unless asked for:
//! `cargo test -p suit-engine --test maths -- --ignored`

use std::path::Path;

use suit_core::{Call, Command, Place};
use suit_engine::Session;
use suit_render::{Prober, Sidecar, Watch};

/// Every maths object on a slide of its own: made, and brought in as Suit brings it in.
fn every_maths_object() -> (Session, Vec<(&'static str, suit_core::VarId)>) {
    let mut session = Session::blank();
    let mut made = Vec::new();
    let mut add = |session: &mut Session, ctor: &'static str| {
        let var = session
            .add_object(ctor)
            .unwrap_or_else(|| panic!("{ctor} is made"));
        made.push((ctor, var));
    };
    for ctor in [
        "Vector",
        "BulletedList",
        "Title",
        "BarChart",
        "Matrix",
        "Table",
        "Cells",
        "Tree",
        "Mapping",
    ] {
        add(&mut session, ctor);
        session.clear_slide();
    }
    add(&mut session, "Listing");
    add(&mut session, "Highlight");
    session.clear_slide();
    session.add_object("Axes").unwrap();
    session.add_object("Plot").unwrap();
    add(&mut session, "Area");
    add(&mut session, "AxisLabels");
    add(&mut session, "Riemann");
    session.clear_slide();
    session.add_object("Line").unwrap();
    let arrow = session.add_object("Arrow").unwrap();
    // Two lines that meet: the arrow turned about its middle, which is the line's.
    session.insert_step(Command::Apply {
        target: Place::var(arrow),
        call: Call::new("rotate").arg("angle", 1.0),
    });
    add(&mut session, "Angle");
    add(&mut session, "RightAngle");
    (session, made)
}

#[test]
#[ignore = "needs Manim"]
fn every_maths_object_is_drawn_by_manim() {
    let (session, made) = every_maths_object();
    assert_eq!(session.checked.diagnostics, []);
    let mut prober = Prober::new(Sidecar::locate(Path::new(env!("CARGO_MANIFEST_DIR"))));
    let shown = prober
        .probe(
            &session.deck,
            &session.sig,
            &session.checked,
            Watch::patient(),
        )
        .expect("Manim runs");
    assert_eq!(shown.error, None);
    // What the graph found out about its rule is said of every graph; nothing else is.
    assert!(
        shown
            .remarks
            .iter()
            .all(|remark| remark.what == "plot" && !remark.missing),
        "{:?}",
        shown.remarks
    );
    for (ctor, var) in made {
        let drawn = shown
            .steps
            .iter()
            .filter(|step| step.boxes.get(&var).is_some_and(|bounds| bounds.on))
            .map(|step| {
                step.drawn
                    .iter()
                    .filter(|drawn| drawn.owners.iter().any(|(owner, _)| *owner == var))
                    .count()
            })
            .max();
        assert!(
            drawn.is_some_and(|shapes| shapes > 0),
            "{ctor} is on the slide and has shapes to draw: {drawn:?}"
        );
    }
}

#[test]
#[ignore = "needs Manim"]
fn a_matrix_moves_every_point_where_it_says() {
    let mut session = Session::blank();
    let square = session.add_object("Square").unwrap();
    // A shear: (x, y) goes to (x + y, y). The square from -1 to 1 becomes a slanted one
    // from -2 to 2 across, as high as it was.
    session.transform_slide([1.0, 1.0, 0.0, 1.0]).unwrap();
    assert_eq!(session.checked.diagnostics, []);
    let mut prober = Prober::new(Sidecar::locate(Path::new(env!("CARGO_MANIFEST_DIR"))));
    let shown = prober
        .probe(
            &session.deck,
            &session.sig,
            &session.checked,
            Watch::patient(),
        )
        .expect("Manim runs");
    assert_eq!(shown.error, None);
    let last = shown.steps.last().unwrap();
    let [left, bottom, right, top] = last.boxes[&square].rect;
    let near = |a: f32, b: f32| (a - b).abs() < 0.02;
    assert!(
        near(left, -2.0) && near(right, 2.0) && near(bottom, -1.0) && near(top, 1.0),
        "{:?}",
        last.boxes[&square].rect
    );
}

/// What the checker says of an object's parts from its text alone is what Manim makes of
/// it, and an object that came piece by piece leaves as one.
#[test]
#[ignore = "needs Manim"]
fn the_parts_an_object_lists_are_the_parts_it_has() {
    use suit_core::{Anim, Deck, DeckConfig, Object};
    use suit_render::Part;

    let mapping = |domain: &str, codomain: &str, pairs: &str| {
        Object::new("Mapping")
            .arg("domain", domain)
            .arg("codomain", codomain)
            .arg("pairs", pairs)
    };
    let cells = |values: &str| Object::new("Cells").arg("values", values);
    let mut deck = Deck::new(DeckConfig::default());
    for (made, pieces) in [
        (mapping("1, 2, 3", "a b", "1-a, 2 - b\n3-b, 3-c, x"), 3),
        (mapping("1 | 2 |", "", "1-, 2-x"), 2),
        (mapping("a & a, b", "c", "a-c, b-c, a, b-c"), 3),
        (mapping("", "", ""), 2),
        (cells("7, 1,, 4"), 4),
        (cells("5 | 6, 7"), 2),
        (cells("5 6  7"), 3),
        (cells(""), 1),
    ] {
        let mut slide = deck.add_slide("One");
        let whole = slide.object("whole", made);
        let piece = |index| Anim::prim("FadeIn").arg("mobject", &whole.child(index));
        slide.play((0..pieces).map(piece).collect());
        slide.play(vec![Anim::prim("FadeOut").arg("mobject", &whole)]);
    }
    let mut slide = deck.add_slide("Axes");
    let axes = slide.object("axes", Object::new("Axes"));
    let names = slide.object("names", Object::new("AxisLabels").arg("axes", &axes));
    let piece = |index| Anim::prim("Write").arg("vmobject", &names.child(index));
    slide.play((0..2).map(piece).collect());
    slide.play(vec![Anim::prim("FadeOut").arg("mobject", &names)]);

    let session = Session::from_template(&deck);
    assert_eq!(session.checked.diagnostics, []);
    let mut prober = Prober::new(Sidecar::locate(Path::new(env!("CARGO_MANIFEST_DIR"))));
    let (sig, checked) = (&session.sig, &session.checked);
    let shown = prober.probe(&session.deck, sig, checked, Watch::patient());
    let shown = shown.unwrap();
    assert_eq!(shown.error, None);

    fn agree(object: &suit_check::ObjectState, sig: &suit_sig::Signature, made: &Part) -> usize {
        fn at(
            object: &suit_check::ObjectState,
            sig: &suit_sig::Signature,
            made: &Part,
            path: &mut Vec<u32>,
        ) -> usize {
            let said = object.parts(sig, path);
            if let Some(said) = said {
                assert_eq!(said, made.parts.len(), "{path:?} of {made:?}");
            }
            let mut known = usize::from(said.is_some());
            for (index, part) in made.parts.iter().enumerate() {
                if let Some(part) = part {
                    path.push(index as u32);
                    known += at(object, sig, part, path);
                    path.pop();
                }
            }
            known
        }
        at(object, sig, made, &mut Vec::new())
    }
    let mut known = 0;
    for (index, report) in session.checked.slides.iter().enumerate() {
        let last = shown.last_of(index).unwrap();
        for object in &report.exit {
            known += agree(object, &session.sig, &last.parts[&object.var]);
        }
        // Everything that came has left, whichever way it came.
        assert_eq!(last.drawn.len(), 0, "slide {}", index + 1);
    }
    assert!(known > 40, "{known} were compared");
}
