//! Pieces and templates to start from: Suit's own, and the person's.
//!
//! A piece is a slide's worth of objects and animations, put on the slide being made: a
//! listing whose lines light up in turn, a function drawn as a mapping. A template is a
//! deck to start from, or whose slides are added to the one being made. Both are decks,
//! kept as the deck files that Suit opens anyway: one with a single slide is a piece, one
//! with several a template.
//!
//! Suit's own are built into it (`library/` beside this crate's sources, written by
//! `tools/library.py`). The person's are kept in a folder of their own, one folder in it
//! for each family: whatever is put there, by Suit or by hand, is in the library the next
//! time it is looked at.

use std::{
    borrow::Cow,
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

use suit_core::{Command, Deck, Mention, NodeId, Slide, SlideContent, SlideId, VarId, each_var};

use crate::{Session, edit::name_of_a_piece, recovery::write_safely};

/// The family the person's own go into when they are not in a folder of one.
pub const MINE: &str = "My own";

/// One piece or template.
#[derive(Clone, Debug)]
pub struct Item {
    pub name: String,
    /// What it is, in a sentence or two.
    pub about: String,
    /// What it is for: "Programming", "Functions and mappings", or one of the person's.
    pub family: String,
    pub deck: Deck,
    /// What it looks like once it has played, as PNG.
    pub picture: Option<Cow<'static, [u8]>>,
    /// The file it was read from; `None` for those that come with Suit.
    pub file: Option<PathBuf>,
}

impl Item {
    /// Whether it is a deck to start from rather than something to put on a slide.
    pub fn is_template(&self) -> bool {
        self.deck.slides.len() > 1
    }

    /// Whether it came with Suit.
    pub fn is_builtin(&self) -> bool {
        self.file.is_none()
    }

    /// Whether `typed` is about it: every word of it is in its name, what it is, or its
    /// family.
    pub fn matches(&self, typed: &str) -> bool {
        let said = format!("{} {} {}", self.name, self.about, self.family).to_lowercase();
        typed
            .to_lowercase()
            .split_whitespace()
            .all(|word| said.contains(word))
    }
}

/// Everything there is to start from.
#[derive(Clone, Debug, Default)]
pub struct Library {
    pub items: Vec<Item>,
    /// Where the person's own are kept, if they are.
    pub folder: Option<PathBuf>,
    /// The files in that folder that could not be read, and why.
    pub problems: Vec<String>,
}

impl Library {
    /// What comes with Suit.
    pub fn builtin() -> Library {
        let items = crate::builtin_library::BUILTIN
            .iter()
            .map(|own| Item {
                name: own.name.to_owned(),
                about: own.about.to_owned(),
                family: own.family.to_owned(),
                deck: serde_json::from_str(own.deck)
                    .unwrap_or_else(|problem| panic!("{} is a deck: {problem}", own.name)),
                picture: Some(Cow::Borrowed(own.picture)),
                file: None,
            })
            .collect();
        Library {
            items,
            folder: None,
            problems: Vec::new(),
        }
    }

    /// What comes with Suit, and what the person keeps in `folder`.
    pub fn with_folder(folder: &Path) -> Library {
        let mut library = Library::builtin();
        library.folder = Some(folder.to_path_buf());
        library.read_folder();
        library
    }

    /// Reads the person's folder again, for what was added to it or taken out.
    pub fn refresh(&mut self) {
        self.items.retain(Item::is_builtin);
        self.problems.clear();
        self.read_folder();
    }

    fn read_folder(&mut self) {
        let Some(folder) = self.folder.clone() else {
            return;
        };
        let mut found = Vec::new();
        for (file, family) in deck_files(&folder) {
            match read_item(&file, &family) {
                Ok(item) => found.push(item),
                Err(problem) => self.problems.push(problem),
            }
        }
        found.sort_by(|a, b| (&a.family, &a.name).cmp(&(&b.family, &b.name)));
        self.items.extend(found);
    }

    /// The families, Suit's in their order first, then the person's by name.
    pub fn families(&self) -> Vec<&str> {
        let mut families: Vec<&str> = Vec::new();
        for item in &self.items {
            if !families.contains(&item.family.as_str()) {
                families.push(&item.family);
            }
        }
        families
    }

    /// The person's families: the folders there are, whether anything is in them yet.
    pub fn own_families(&self) -> Vec<String> {
        let mut families = BTreeSet::new();
        families.insert(MINE.to_owned());
        if let Some(folder) = &self.folder
            && let Ok(entries) = fs::read_dir(folder)
        {
            for entry in entries.flatten() {
                if entry.path().is_dir()
                    && let Some(name) = entry.file_name().to_str()
                    && !name.starts_with('.')
                {
                    families.insert(name.to_owned());
                }
            }
        }
        families.into_iter().collect()
    }

    /// Keeps `deck` in the person's folder as `name`, in the family `family`, with
    /// `picture` (PNG) beside it if there is one. Does not overwrite what is there unless
    /// `replace`. Returns the file it was written to.
    pub fn keep(
        &mut self,
        family: &str,
        name: &str,
        deck: &Deck,
        picture: Option<&[u8]>,
        replace: bool,
    ) -> Result<PathBuf, String> {
        let folder = self
            .folder
            .clone()
            .ok_or("Suit has no folder of its own to keep a library in.")?;
        let stem = file_stem(name).ok_or("Give it a name first.")?;
        let family = family.trim();
        let family = match file_stem(family) {
            Some(family) if family != MINE => family,
            _ => MINE.to_owned(),
        };
        let place = folder.join(&family);
        let file = place.join(format!("{stem}.suit.json"));
        if file.exists() && !replace {
            return Err(format!(
                "There is already something called “{stem}” in {family}."
            ));
        }
        fs::create_dir_all(&place)
            .map_err(|problem| format!("cannot make {}: {problem}", place.display()))?;
        let text = serde_json::to_string_pretty(deck).map_err(|problem| problem.to_string())?;
        write_safely(&file, text.as_bytes())
            .map_err(|problem| format!("cannot write {}: {problem}", file.display()))?;
        let png = file.with_file_name(format!("{stem}.png"));
        match picture {
            Some(picture) => write_safely(&png, picture)
                .map_err(|problem| format!("cannot write {}: {problem}", png.display()))?,
            None => {
                let _ = fs::remove_file(&png);
            }
        }
        self.refresh();
        Ok(file)
    }
}

/// The library as Suit's own builds it, for the tests: every piece and template, with
/// the family each is in.
pub fn builtin_names() -> Vec<(&'static str, &'static str)> {
    crate::builtin_library::BUILTIN
        .iter()
        .map(|own| (own.family, own.name))
        .collect()
}

/// A name made fit to be a file's: what a file name cannot hold taken out. `None` if
/// nothing is left.
fn file_stem(name: &str) -> Option<String> {
    let kept: String = name
        .trim()
        .chars()
        .filter(|c| !matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|'))
        .filter(|c| !c.is_control())
        .collect();
    let kept = kept.trim().trim_matches('.').trim().to_owned();
    (!kept.is_empty()).then_some(kept)
}

/// The deck files in `folder`, each with the family it is in: the folder it is in, or
/// [`MINE`] if it is in `folder` itself.
fn deck_files(folder: &Path) -> Vec<(PathBuf, String)> {
    let mut found = Vec::new();
    let Ok(entries) = fs::read_dir(folder) else {
        return found;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        if path.is_dir() {
            if let Ok(inside) = fs::read_dir(&path) {
                found.extend(
                    inside
                        .flatten()
                        .map(|entry| entry.path())
                        .filter(|path| is_deck_file(path))
                        .map(|path| (path, name.clone())),
                );
            }
        } else if is_deck_file(&path) {
            found.push((path, MINE.to_owned()));
        }
    }
    found
}

fn is_deck_file(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.ends_with(".suit.json"))
}

fn read_item(file: &Path, family: &str) -> Result<Item, String> {
    let text = fs::read_to_string(file)
        .map_err(|problem| format!("cannot read {}: {problem}", file.display()))?;
    let deck: Deck = serde_json::from_str(&text)
        .map_err(|problem| format!("{} is not a deck: {problem}", file.display()))?;
    let file_name = file.file_name().unwrap_or_default().to_string_lossy();
    let name = file_name.trim_end_matches(".suit.json").to_owned();
    // What a piece is, it says in its first slide's notes, as a deck says what to say.
    let about = deck
        .slides
        .first()
        .map(|slide| slide.config.notes.trim())
        .and_then(|notes| notes.split("\n\n").next())
        .unwrap_or_default()
        .replace('\n', " ");
    let picture = fs::read(file.with_file_name(format!("{name}.png")))
        .ok()
        .map(Cow::Owned);
    Ok(Item {
        name,
        about,
        family: family.to_owned(),
        deck,
        picture,
        file: Some(file.to_path_buf()),
    })
}

/// The steps of `deck`'s slides, one slide after another.
fn steps_of(deck: &Deck) -> impl Iterator<Item = &Command> {
    deck.slides
        .iter()
        .filter_map(|slide| match &slide.content {
            SlideContent::Blueprint(blueprint) => Some(blueprint),
            SlideContent::Media { .. } => None,
        })
        .flat_map(|blueprint| blueprint.body.iter().map(|node| &node.item))
}

impl Session {
    /// Puts the steps of `piece` after the selected step, as one change, and selects the
    /// last of them. What it makes is made anew, under its own names where they are free.
    /// `None` if there is nowhere to put steps, or the piece has none.
    pub fn insert_piece(&mut self, piece: &Deck, name: &str) -> Option<NodeId> {
        self.body()?;
        let commands: Vec<Command> = steps_of(piece).cloned().collect();
        if commands.is_empty() {
            return None;
        }
        self.change(&format!("Add {name}"), None, |session| {
            let mut made = BTreeMap::new();
            let copies = commands
                .iter()
                .map(|command| {
                    session
                        .deck
                        .copy_from(piece, command, &mut made, &name_of_a_piece)
                })
                .collect();
            session.insert(copies)
        })
    }

    /// Puts copies of `template`'s slides after the selected one, as one change, and
    /// selects the first of them.
    pub fn insert_slides(&mut self, template: &Deck, name: &str) {
        if template.slides.is_empty() {
            return;
        }
        self.change(&format!("Add the slides of {name}"), None, |session| {
            let mut made = BTreeMap::new();
            let at = (session.slide + 1).min(session.deck.slides.len());
            for (offset, slide) in template.slides.iter().enumerate() {
                let content = match &slide.content {
                    SlideContent::Blueprint(blueprint) => {
                        let mut body = Vec::with_capacity(blueprint.body.len());
                        for step in &blueprint.body {
                            let command = session.deck.copy_from(
                                template,
                                &step.item,
                                &mut made,
                                &name_of_a_piece,
                            );
                            body.push(session.deck.adopt(command));
                        }
                        SlideContent::Blueprint(suit_core::Blueprint { body })
                    }
                    media @ SlideContent::Media { .. } => media.clone(),
                };
                let copy = Slide {
                    id: SlideId(session.deck.fresh_id()),
                    title: slide.title.clone(),
                    config: slide.config.clone(),
                    content,
                };
                session.deck.slides.insert(at + offset, copy);
            }
            (session.slide, session.step) = (at, None);
        });
    }

    /// A new deck that starts as `template` is, not yet saved anywhere.
    pub fn from_template(template: &Deck) -> Session {
        Session::new(template.clone(), None)
    }

    /// The selected slide as a deck of its own, to be kept as a piece: with the deck's
    /// settings, and only the names it uses. Refused, saying which, if the slide uses
    /// objects made on slides before it: a piece has to make everything it uses.
    pub fn slide_alone(&self) -> Result<Deck, String> {
        let slide = self
            .deck
            .slides
            .get(self.slide)
            .ok_or("There is no slide to keep.")?;
        let SlideContent::Blueprint(blueprint) = &slide.content else {
            return Err("A slide that shows a video is not something to keep as a piece.".into());
        };
        if blueprint.body.is_empty() {
            return Err("The slide has no steps yet: there is nothing to keep.".into());
        }
        let mut made = BTreeSet::new();
        let mut used = BTreeSet::new();
        let mut before = Vec::new();
        for node in &blueprint.body {
            let mut command = node.item.clone();
            each_var(&mut command, &mut |var, mention| {
                used.insert(*var);
                match mention {
                    Mention::Makes | Mention::Binds => {
                        made.insert(*var);
                    }
                    Mention::Uses if !made.contains(var) => before.push(*var),
                    Mention::Uses => {}
                }
            });
        }
        let mut names: Vec<String> = before
            .iter()
            .filter(|var| **var != suit_core::UNBOUND)
            .filter_map(|var| self.deck.names.get(var).cloned())
            .collect();
        names.sort();
        names.dedup();
        if !names.is_empty() {
            return Err(format!(
                "This slide uses {}, made on a slide before it. A piece has to make \
                 everything it uses: copy those steps onto this slide first, or keep the \
                 whole deck as a template.",
                list_of(&names)
            ));
        }
        let names: BTreeMap<VarId, String> = self
            .deck
            .names
            .iter()
            .filter(|(var, _)| used.contains(var))
            .map(|(var, name)| (*var, name.clone()))
            .collect();
        Ok(Deck {
            config: self.deck.config.clone(),
            slides: vec![slide.clone()],
            names,
            next_id: self.deck.next_id,
        })
    }
}

/// `a`, `a and b`, `a, b and c`.
fn list_of(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_made_fit_for_a_file() {
        assert_eq!(file_stem(" Binary search "), Some("Binary search".into()));
        assert_eq!(file_stem("a/b: c?"), Some("ab c".into()));
        assert_eq!(file_stem(" ../ "), None);
    }

    #[test]
    fn names_are_listed_the_way_they_are_said() {
        let names = |list: &[&str]| list.iter().map(|name| name.to_string()).collect::<Vec<_>>();
        assert_eq!(list_of(&names(&["axes"])), "axes");
        assert_eq!(list_of(&names(&["a", "b", "c"])), "a, b and c");
    }
}
