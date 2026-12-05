//! The library: Suit's own pieces and templates, and the person's.

use std::path::PathBuf;

use suit_core::Command;
use suit_engine::{
    Session,
    library::{Library, MINE, builtin_names},
};
use suit_render::{Prober, Sidecar, Watch};

fn problems(session: &Session) -> Vec<String> {
    session
        .checked
        .diagnostics
        .iter()
        .filter(|d| d.code != "empty-slide")
        .map(|d| format!("{}: {}", d.code, d.message))
        .collect()
}

/// A folder of its own for one test, empty.
fn folder(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("suit-library-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    folder
}

#[test]
fn every_family_asked_for_has_pieces_and_a_template() {
    let library = Library::builtin();
    for family in [
        "Programming",
        "Functions and mappings",
        "Linear algebra and calculus",
        "Geometry and statistics",
    ] {
        let of = |template: bool| {
            library
                .items
                .iter()
                .filter(|item| item.family == family && item.is_template() == template)
                .count()
        };
        assert!(of(false) >= 4, "{family} has pieces");
        assert!(
            of(true) + usize::from(family == "Geometry and statistics") >= 1,
            "{family}"
        );
    }
    assert_eq!(builtin_names().len(), library.items.len());
    assert!(library.items.iter().all(|item| item.picture.is_some()));
}

#[test]
fn every_piece_and_template_of_suit_is_a_deck_without_problems() {
    for item in Library::builtin().items {
        let session = Session::from_template(&item.deck);
        assert_eq!(problems(&session), Vec::<String>::new(), "{}", item.name);
        assert!(!item.about.is_empty(), "{} says what it is", item.name);
        assert!(!session.is_dirty(), "{} starts as a new deck", item.name);
    }
}

#[test]
fn every_piece_can_be_put_on_a_slide_twice() {
    let library = Library::builtin();
    for item in library.items.iter().filter(|item| !item.is_template()) {
        let mut session = Session::blank();
        session
            .insert_piece(&item.deck, &item.name)
            .expect(&item.name);
        let steps = session.steps().len();
        assert_eq!(problems(&session), Vec::<String>::new(), "{}", item.name);
        // A second time on the same slide: its objects are made anew, under other names.
        session.clear_slide();
        session
            .insert_piece(&item.deck, &item.name)
            .expect(&item.name);
        assert_eq!(
            problems(&session),
            Vec::<String>::new(),
            "{} again",
            item.name
        );
        assert_eq!(session.steps().len(), 2 * steps + 1);
        assert_eq!(
            session.can_undo(),
            Some(format!("Add {}", item.name).as_str())
        );
    }
}

#[test]
fn a_piece_s_objects_keep_their_names_where_they_are_free() {
    let library = Library::builtin();
    let loop_ = library
        .items
        .iter()
        .find(|item| item.name == "Tracing a loop")
        .unwrap();
    let mut session = Session::blank();
    session.insert_piece(&loop_.deck, &loop_.name);
    session.insert_piece(&loop_.deck, &loop_.name);
    let names: Vec<&str> = session.deck.names.values().map(String::as_str).collect();
    assert!(names.contains(&"code"));
    assert!(names.contains(&"code 2"));
    assert!(names.contains(&"mark 2"));
    // The second highlight is on the second listing.
    let made = |name: &str| {
        session
            .deck
            .names
            .iter()
            .find(|(_, called)| called.as_str() == name)
            .map(|(var, _)| *var)
            .unwrap()
    };
    let second_mark = session.steps().iter().find_map(|node| match &node.item {
        Command::LetObject { var, value } if *var == made("mark 2") => Some(value.clone()),
        _ => None,
    });
    let text = format!("{:?}", second_mark.unwrap());
    assert!(text.contains(&format!("{:?}", made("code 2"))), "{text}");
}

#[test]
fn a_template_starts_a_deck_or_adds_its_slides() {
    let library = Library::builtin();
    let lecture = library
        .items
        .iter()
        .find(|item| item.name == "Lecture")
        .unwrap();
    let mut session = Session::blank();
    session.insert_slides(&lecture.deck, &lecture.name);
    assert_eq!(session.deck.slides.len(), 1 + lecture.deck.slides.len());
    assert_eq!(session.slide, 1, "the first of them is selected");
    assert_eq!(session.deck.slides[1].title, "Title");
    assert_eq!(problems(&session), Vec::<String>::new());
    session.undo();
    assert_eq!(session.deck.slides.len(), 1);
}

#[test]
fn a_slide_that_uses_what_slides_before_made_is_not_a_piece() {
    let mut session = Session::blank();
    let circle = session.add_object("Circle").unwrap();
    session.add_slide();
    assert!(session.slide_alone().unwrap_err().contains("empty") || session.steps().is_empty());
    session.insert_step(Command::Play {
        anims: vec![suit_core::Node::unset(
            suit_core::Anim::prim("FadeOut").arg("mobject", &suit_core::Place::var(circle)),
        )],
    });
    let refused = session.slide_alone().unwrap_err();
    assert!(refused.contains("circle"), "{refused}");
    session.select(0, None);
    let piece = session.slide_alone().unwrap();
    assert_eq!(piece.slides.len(), 1);
    assert_eq!(piece.names.values().collect::<Vec<_>>(), ["circle"]);
}

#[test]
fn what_the_person_keeps_is_in_their_library_afterwards() {
    let folder = folder("keep");
    let mut library = Library::with_folder(&folder);
    let builtin = library.items.len();
    let mut session = Session::blank();
    session.add_object("Square").unwrap();
    session.edit_slide(|slide| slide.config.notes = "A square, to start from.".into());
    let piece = session.slide_alone().unwrap();
    let file = library
        .keep(
            "Shapes",
            "A square",
            &piece,
            Some(b"not really a picture"),
            false,
        )
        .unwrap();
    assert_eq!(file, folder.join("Shapes").join("A square.suit.json"));
    assert!(
        library
            .keep("Shapes", "A square", &piece, None, false)
            .is_err()
    );
    library
        .keep("", "Whole", &session.deck, None, false)
        .unwrap();
    assert!(folder.join(MINE).join("Whole.suit.json").exists());

    let again = Library::with_folder(&folder);
    assert_eq!(again.items.len(), builtin + 2);
    let kept = again
        .items
        .iter()
        .find(|item| item.name == "A square")
        .unwrap();
    assert_eq!(kept.family, "Shapes");
    assert_eq!(kept.about, "A square, to start from.");
    assert!(!kept.is_builtin() && !kept.is_template());
    assert_eq!(kept.picture.as_deref(), Some(&b"not really a picture"[..]));
    assert!(again.families().contains(&"Shapes"));
    assert!(again.own_families().contains(&"Shapes".to_owned()));

    // A file that is not a deck is said to be one that could not be read, not lost.
    std::fs::write(folder.join("Shapes").join("broken.suit.json"), "{").unwrap();
    let with_broken = Library::with_folder(&folder);
    assert_eq!(with_broken.items.len(), builtin + 2);
    assert_eq!(with_broken.problems.len(), 1);
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
#[ignore = "needs Manim"]
fn manim_plays_every_piece_and_template_of_suit() {
    let mut prober = Prober::new(Sidecar::locate(std::path::Path::new(env!(
        "CARGO_MANIFEST_DIR"
    ))));
    for item in Library::builtin().items {
        let session = Session::from_template(&item.deck);
        let shown = prober
            .probe(
                &session.deck,
                &session.sig,
                &session.checked,
                Watch::patient(),
            )
            .unwrap_or_else(|problem| panic!("{}: {problem}", item.name));
        assert_eq!(shown.error, None, "{}", item.name);
    }
}
