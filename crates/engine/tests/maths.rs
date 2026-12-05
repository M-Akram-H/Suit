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
