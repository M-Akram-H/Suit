//! Copies of steps: a step pasted, a slide duplicated.

use std::collections::BTreeMap;

use crate::{
    Anim, Arg, Args, Call, Command, Deck, Expr, Node, NodeId, Object, Place, UNBOUND, Updater,
    VarId, build::UNSET,
};

/// How a command mentions a variable.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mention {
    /// It makes it: an object or a value with a name of its own.
    Makes,
    /// It makes it for its own use: the parameter of a function, the time step of
    /// something that keeps being done.
    Binds,
    /// It uses it.
    Uses,
}

impl Deck {
    /// What `command` does, as a step that can be put somewhere else: no node in it has an
    /// id yet, so inserting it gives each a fresh one, and every variable it makes is a
    /// new one, named by `name` from the name of the one it is a copy of.
    ///
    /// `made` says which variable each one became. It is added to, and what is in it
    /// already is used: a step copied after the step that makes an object means the copy
    /// of that object, where there is one. So a run of steps is copied by passing the
    /// same `made` for each, in order.
    pub fn copy_of(
        &mut self,
        command: &Command,
        made: &mut BTreeMap<VarId, VarId>,
        name: &dyn Fn(&Deck, &str) -> String,
    ) -> Command {
        self.copy_named(command, None, made, name)
    }

    /// The same for a step of another deck, `from`: a piece from the library, a slide of
    /// a template. Every variable it mentions is one of `from`'s, so each becomes one of
    /// this deck's; one it uses without its having been made in a step copied before is
    /// made anew as well, under a name nothing has, and so is said to be used before it
    /// is made rather than taken to mean something else.
    pub fn copy_from(
        &mut self,
        from: &Deck,
        command: &Command,
        made: &mut BTreeMap<VarId, VarId>,
        name: &dyn Fn(&Deck, &str) -> String,
    ) -> Command {
        self.copy_named(command, Some(&from.names), made, name)
    }

    fn copy_named(
        &mut self,
        command: &Command,
        foreign: Option<&BTreeMap<VarId, String>>,
        made: &mut BTreeMap<VarId, VarId>,
        name: &dyn Fn(&Deck, &str) -> String,
    ) -> Command {
        let mut copy = command.clone();
        let mut new = Vec::new();
        each_var(&mut copy, &mut |var, mention| {
            let unknown = foreign.is_some() && !made.contains_key(var);
            if (mention != Mention::Uses || unknown) && *var != UNBOUND {
                new.push((*var, mention));
            }
        });
        for (var, mention) in new {
            if mention == Mention::Uses && made.contains_key(&var) {
                // Used twice in the step, and made anew the first time.
                continue;
            }
            let names = foreign.unwrap_or(&self.names);
            let old = names.get(&var).cloned().unwrap_or_default();
            let called = match mention {
                Mention::Makes | Mention::Uses => name(self, &old),
                Mention::Binds => old,
            };
            made.insert(var, self.fresh_var(&called));
        }
        each_var(&mut copy, &mut |var, _| {
            if let Some(copied) = made.get(var) {
                *var = *copied;
            }
        });
        each_id(&mut copy, &mut |id| *id = UNSET);
        copy
    }
}

/// Calls `visit` on every variable `command` mentions, in the order it mentions them.
pub fn each_var(command: &mut Command, visit: &mut impl FnMut(&mut VarId, Mention)) {
    match command {
        Command::LetObject { var, value } => {
            object_vars(value, visit);
            visit(var, Mention::Makes);
        }
        Command::LetValue { var, value } => {
            expr_vars(value, visit);
            visit(var, Mention::Makes);
        }
        Command::Apply { target, call } => {
            visit(&mut target.root, Mention::Uses);
            call_vars(call, visit);
        }
        Command::Add { targets } | Command::Remove { targets } => places_vars(targets, visit),
        Command::Play { anims } => anims.iter_mut().for_each(|anim| anim_vars(anim, visit)),
        Command::Wait { .. } => {}
        Command::Attach { target, updater } => {
            visit(&mut target.root, Mention::Uses);
            match updater {
                Updater::Always(call) => call_vars(call, visit),
                Updater::Every { dt, call } => {
                    visit(dt, Mention::Binds);
                    call_vars(call, visit);
                }
            }
        }
        Command::Detach { target } => visit(&mut target.root, Mention::Uses),
        Command::Raw(raw) => {
            let iface = &mut raw.iface;
            for (place, _) in iface.requires.iter_mut().chain(&mut iface.ensures) {
                visit(&mut place.root, Mention::Uses);
            }
            for (var, _, _) in &mut iface.defines {
                visit(var, Mention::Makes);
            }
        }
    }
}

fn places_vars(places: &mut [Place], visit: &mut impl FnMut(&mut VarId, Mention)) {
    for place in places {
        visit(&mut place.root, Mention::Uses);
    }
}

fn object_vars(node: &mut Node<Object>, visit: &mut impl FnMut(&mut VarId, Mention)) {
    match &mut node.item {
        Object::New { args, .. } => args_vars(args, visit),
        Object::Group { items, .. } => places_vars(items, visit),
        Object::Copy(place) => visit(&mut place.root, Mention::Uses),
        Object::Chain { base, call } => {
            object_vars(base, visit);
            call_vars(call, visit);
        }
    }
}

fn call_vars(call: &mut Call, visit: &mut impl FnMut(&mut VarId, Mention)) {
    args_vars(&mut call.args, visit);
}

fn args_vars(args: &mut Args, visit: &mut impl FnMut(&mut VarId, Mention)) {
    for (_, arg) in args {
        match arg {
            Arg::Expr(expr) => expr_vars(expr, visit),
            Arg::Object(object) => object_vars(object, visit),
            Arg::Fun { param, body } => {
                visit(param, Mention::Binds);
                expr_vars(body, visit);
            }
            Arg::Rate(_) => {}
        }
    }
}

fn anim_vars(node: &mut Node<Anim>, visit: &mut impl FnMut(&mut VarId, Mention)) {
    match &mut node.item {
        Anim::Prim { args, .. } => args_vars(args, visit),
        Anim::Animate { target, calls, .. } => {
            visit(&mut target.root, Mention::Uses);
            calls.iter_mut().for_each(|call| call_vars(call, visit));
        }
        Anim::Par { items, .. } | Anim::Seq { items, .. } => {
            items.iter_mut().for_each(|item| anim_vars(item, visit))
        }
    }
}

fn expr_vars(expr: &mut Expr, visit: &mut impl FnMut(&mut VarId, Mention)) {
    match expr {
        Expr::Var(var) => visit(var, Mention::Uses),
        Expr::Place(place) => visit(&mut place.root, Mention::Uses),
        Expr::Vec3(parts) => parts.iter_mut().for_each(|part| expr_vars(part, visit)),
        Expr::Call { args, .. } => args.iter_mut().for_each(|arg| expr_vars(arg, visit)),
        Expr::If {
            cond,
            then,
            otherwise,
        } => {
            for part in [cond, then, otherwise] {
                expr_vars(part, visit);
            }
        }
        Expr::Query { target, args, .. } => {
            visit(&mut target.root, Mention::Uses);
            args_vars(args, visit);
        }
        Expr::Real(_)
        | Expr::Int(_)
        | Expr::Bool(_)
        | Expr::Str(_)
        | Expr::Color(_)
        | Expr::Const(_) => {}
    }
}

/// Calls `visit` on the id of every node inside `command`.
fn each_id(command: &mut Command, visit: &mut impl FnMut(&mut NodeId)) {
    match command {
        Command::LetObject { value, .. } => object_ids(value, visit),
        Command::Apply { call, .. } => args_ids(&mut call.args, visit),
        Command::Play { anims } => anims.iter_mut().for_each(|anim| anim_ids(anim, visit)),
        Command::Attach { updater, .. } => {
            let (Updater::Always(call) | Updater::Every { call, .. }) = updater;
            args_ids(&mut call.args, visit);
        }
        Command::LetValue { .. }
        | Command::Add { .. }
        | Command::Remove { .. }
        | Command::Wait { .. }
        | Command::Detach { .. }
        | Command::Raw(_) => {}
    }
}

fn object_ids(node: &mut Node<Object>, visit: &mut impl FnMut(&mut NodeId)) {
    visit(&mut node.id);
    match &mut node.item {
        Object::New { args, .. } => args_ids(args, visit),
        Object::Chain { base, call } => {
            object_ids(base, visit);
            args_ids(&mut call.args, visit);
        }
        Object::Group { .. } | Object::Copy(_) => {}
    }
}

fn args_ids(args: &mut Args, visit: &mut impl FnMut(&mut NodeId)) {
    for (_, arg) in args {
        if let Arg::Object(object) = arg {
            object_ids(object, visit);
        }
    }
}

fn anim_ids(node: &mut Node<Anim>, visit: &mut impl FnMut(&mut NodeId)) {
    visit(&mut node.id);
    match &mut node.item {
        Anim::Prim { args, .. } => args_ids(args, visit),
        Anim::Animate { calls, .. } => calls
            .iter_mut()
            .for_each(|call| args_ids(&mut call.args, visit)),
        Anim::Par { items, .. } | Anim::Seq { items, .. } => {
            items.iter_mut().for_each(|item| anim_ids(item, visit))
        }
    }
}
