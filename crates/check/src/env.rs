//! Contexts `Γ` and presence trees `T` (spec §5.1).

use std::collections::BTreeMap;

use suit_core::{Place, Presence, Sym, VarId};
use suit_sig::{Base, Signature};

/// Presence of a place: uniform, or `Mixed` when its parts disagree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Is(Presence),
    Mixed,
}

/// What is known about an object's children.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Shape {
    /// Unknown until the object is built (how many glyphs has a formula?).
    Opaque,
    /// A group: the members, with the kinds they were grouped as.
    Group(Vec<Member>),
    /// Any other object whose parts are known beforehand (`parts::made_of`).
    Made(Vec<Shape>),
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Member {
    pub kind: Sym,
    pub shape: Shape,
}

static OPAQUE: Shape = Shape::Opaque;

impl Shape {
    /// Shape of child `index`; `None` when a group has no such member.
    pub fn child(&self, index: u32) -> Option<&Shape> {
        match self {
            Shape::Opaque => Some(&OPAQUE),
            Shape::Group(members) => members.get(index as usize).map(|m| &m.shape),
            Shape::Made(parts) => parts.get(index as usize),
        }
    }

    /// How many children there are, if that is known.
    pub fn len(&self) -> Option<usize> {
        match self {
            Shape::Opaque => None,
            Shape::Group(members) => Some(members.len()),
            Shape::Made(parts) => Some(parts.len()),
        }
    }

    /// Whether `children` are all that there is to see of it. A child without anything in
    /// it, such as the arrows of a mapping that has none, is not missed.
    fn all_among(&self, children: &BTreeMap<u32, Tree>) -> bool {
        let Some(count) = self.len() else {
            return false;
        };
        (0..count as u32).all(|index| {
            let nothing = || self.child(index).and_then(Shape::len) == Some(0);
            children.contains_key(&index) || nothing()
        })
    }
}

/// Presence tree. Children not listed in a `Split` share `rest`.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Tree {
    Uniform(Presence),
    Split {
        rest: Presence,
        children: BTreeMap<u32, Tree>,
    },
}

impl Tree {
    pub fn state(&self, shape: &Shape) -> State {
        let (rest, children) = match self {
            Tree::Uniform(presence) => return State::Is(*presence),
            Tree::Split { rest, children } => (rest, children),
        };
        let mut common = None;
        for (&index, child) in children {
            match child.state(shape.child(index).unwrap_or(&OPAQUE)) {
                State::Is(p) if common.is_none_or(|c| c == p) => common = Some(p),
                _ => return State::Mixed,
            }
        }
        match common {
            None => State::Is(*rest),
            Some(p) if p == *rest => State::Is(p),
            // Every child is listed, so `rest` describes nothing.
            Some(p) if shape.all_among(children) => State::Is(p),
            _ => State::Mixed,
        }
    }

    /// The subtree at `path`.
    pub fn at(&self, path: &[u32]) -> Tree {
        let mut tree = self;
        for index in path {
            match tree {
                Tree::Uniform(_) => break,
                Tree::Split { rest, children } => match children.get(index) {
                    Some(child) => tree = child,
                    None => return Tree::Uniform(*rest),
                },
            }
        }
        tree.clone()
    }

    /// `Γ[p ↦ π]`: overwrite the subtree at `path` and collapse what became uniform.
    pub fn set(&mut self, shape: &Shape, path: &[u32], presence: Presence) {
        let Some((&first, deeper)) = path.split_first() else {
            *self = Tree::Uniform(presence);
            return;
        };
        if let Tree::Uniform(current) = *self {
            if current == presence {
                return;
            }
            *self = Tree::Split {
                rest: current,
                children: BTreeMap::new(),
            };
        }
        let Tree::Split { rest, children } = self else {
            unreachable!()
        };
        let child_shape = shape.child(first).unwrap_or(&OPAQUE);
        children
            .entry(first)
            .or_insert(Tree::Uniform(*rest))
            .set(child_shape, deeper, presence);
        if let State::Is(uniform) = self.state(shape) {
            *self = Tree::Uniform(uniform);
        }
    }

    /// Whether any part is on scene.
    pub fn any_on(&self) -> bool {
        match self {
            Tree::Uniform(presence) => *presence == Presence::On,
            Tree::Split { rest, children } => {
                *rest == Presence::On || children.values().any(Tree::any_on)
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Object {
    pub kind: Sym,
    pub shape: Shape,
    pub tree: Tree,
    /// Places that took on another object's geometry, with their weakened kind. Nothing
    /// below such a place can be indexed any more (spec §5.4).
    pub reshaped: BTreeMap<Vec<u32>, Sym>,
}

/// Why an object has no part at some path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoPart {
    /// It, or a part on the way there, was morphed into another shape.
    Morphed,
    /// A part on the way there has only this many of its own. `depth` is how much of the
    /// path leads to that one.
    Few { depth: usize, parts: usize },
}

impl Object {
    /// The kind and shape of the part at `path`.
    pub fn part(&self, sig: &Signature, path: &[u32]) -> Result<(Sym, &Shape), NoPart> {
        let reshaped = |path: &[u32]| self.reshaped.get(path);
        let mut kind = reshaped(&[]).unwrap_or(&self.kind).clone();
        let mut shape = &self.shape;
        for (depth, &index) in path.iter().enumerate() {
            if reshaped(&path[..depth]).is_some() {
                return Err(NoPart::Morphed);
            }
            let child = shape.child(index).ok_or(NoPart::Few {
                depth,
                parts: shape.len().unwrap_or(0),
            })?;
            kind = match shape {
                Shape::Group(members) => members[index as usize].kind.clone(),
                Shape::Opaque | Shape::Made(_) => sig.elem(&kind),
            };
            shape = child;
            if let Some(weakened) = reshaped(&path[..=depth]) {
                kind = weakened.clone();
            }
        }
        Ok((kind, shape))
    }

    /// The part at `path` as an object of its own, for a name that stands for that part.
    pub fn taken_out(&self, sig: &Signature, path: &[u32]) -> Result<Object, NoPart> {
        let (kind, shape) = self.part(sig, path)?;
        let below = |(place, kind): (&Vec<u32>, &Sym)| {
            Some((place.strip_prefix(path)?.to_vec(), kind.clone()))
        };
        Ok(Object {
            kind,
            shape: shape.clone(),
            tree: self.tree.at(path),
            reshaped: self.reshaped.iter().filter_map(below).collect(),
        })
    }
}

#[derive(Clone, Debug)]
pub(crate) enum Entry {
    Value(Base),
    Object(Object),
    /// `x ≔ p`: the variable was moved into a group and now names a place inside it.
    Alias(Place),
}

/// An attached updater: the place it sits on and the places its arguments read each frame.
#[derive(Clone, Debug)]
pub(crate) struct Attached {
    pub target: Place,
    pub reads: Vec<Place>,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Env {
    pub vars: BTreeMap<VarId, Entry>,
    pub updaters: Vec<Attached>,
}

impl Env {
    /// Follows aliases until the root is an object. `None` for values and unknown variables.
    pub fn resolve(&self, place: &Place) -> Option<Place> {
        let mut place = place.clone();
        loop {
            match self.vars.get(&place.root)? {
                Entry::Object(_) => return Some(place),
                Entry::Value(_) => return None,
                Entry::Alias(target) => {
                    let mut path = target.path.clone();
                    path.extend_from_slice(&place.path);
                    place = Place {
                        root: target.root,
                        path,
                    };
                }
            }
        }
    }

    pub fn object(&self, root: VarId) -> Option<&Object> {
        match self.vars.get(&root)? {
            Entry::Object(object) => Some(object),
            _ => None,
        }
    }

    /// Sets the presence of a resolved place.
    pub fn set(&mut self, place: &Place, presence: Presence) {
        if let Some(Entry::Object(object)) = self.vars.get_mut(&place.root) {
            object.tree.set(&object.shape, &place.path, presence);
        }
    }

    /// Whether some updater sits on something at least partly on scene.
    pub fn updaters_live(&self) -> bool {
        self.updaters.iter().any(|updater| {
            self.resolve(&updater.target)
                .and_then(|p| Some(self.object(p.root)?.tree.at(&p.path).any_on()))
                .unwrap_or(false)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Presence::{Off, On};

    fn group(n: usize) -> Shape {
        Shape::Group(vec![
            Member {
                kind: "Circle".into(),
                shape: Shape::Opaque
            };
            n
        ])
    }

    #[test]
    fn parts_of_an_opaque_object() {
        let mut tree = Tree::Uniform(On);
        tree.set(&Shape::Opaque, &[0], Off);
        assert_eq!(tree.state(&Shape::Opaque), State::Mixed);
        assert_eq!(tree.at(&[0]).state(&Shape::Opaque), State::Is(Off));
        assert_eq!(tree.at(&[5, 1]).state(&Shape::Opaque), State::Is(On));
        tree.set(&Shape::Opaque, &[0], On);
        assert_eq!(tree, Tree::Uniform(On));
    }

    #[test]
    fn a_group_with_every_member_changed_is_uniform_again() {
        let shape = group(2);
        let mut tree = Tree::Uniform(Off);
        tree.set(&shape, &[0], On);
        assert_eq!(tree.state(&shape), State::Mixed);
        assert!(tree.any_on());
        tree.set(&shape, &[1], On);
        assert_eq!(tree, Tree::Uniform(On));
    }

    #[test]
    fn an_object_with_every_known_part_brought_in_is_wholly_there() {
        let shape = Shape::Made(vec![
            Shape::Made(vec![Shape::Opaque; 2]),
            Shape::Opaque,
            Shape::Made(vec![]),
        ]);
        let mut tree = Tree::Uniform(Off);
        tree.set(&shape, &[1], On);
        tree.set(&shape, &[0, 0], On);
        assert_eq!(tree.state(&shape), State::Mixed);
        tree.set(&shape, &[0, 1], On);
        // The last part has nothing in it that could be missing.
        assert_eq!(tree, Tree::Uniform(On));
    }

    #[test]
    fn aliases_resolve_into_the_group() {
        let (x, g, outer) = (VarId(1), VarId(2), VarId(3));
        let mut env = Env::default();
        let object = Object {
            kind: "Group".into(),
            shape: group(1),
            tree: Tree::Uniform(Off),
            reshaped: BTreeMap::new(),
        };
        env.vars.insert(outer, Entry::Object(object));
        env.vars.insert(
            g,
            Entry::Alias(Place {
                root: outer,
                path: vec![0],
            }),
        );
        env.vars.insert(
            x,
            Entry::Alias(Place {
                root: g,
                path: vec![1],
            }),
        );
        let resolved = env
            .resolve(&Place {
                root: x,
                path: vec![4],
            })
            .unwrap();
        assert_eq!(
            resolved,
            Place {
                root: outer,
                path: vec![0, 1, 4]
            }
        );
    }
}
