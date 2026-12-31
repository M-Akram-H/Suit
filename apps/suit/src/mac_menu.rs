//! The menus along the top of a Mac's screen, and the recent decks the Dock offers when
//! its icon is clicked with the right button.
//!
//! A menu entry does what its button in the window does (`suit_ui::Order`). Cut, copy,
//! paste, undo and select all are handed to the window as the keys they stand for: the
//! menu takes those keys before the window sees them, and this way they still go to the
//! text being typed, if any is.
//!
//! The Dock lists what macOS has been told of as recent documents, so Suit's own list of
//! recent decks is passed on to it. A deck chosen there comes as one opened from the
//! Finder does.

#![allow(unsafe_code)]

use std::{
    cell::RefCell,
    path::{Path, PathBuf},
    process::Command,
    sync::mpsc::{self, Receiver, Sender},
    time::{Duration, Instant},
};

use eframe::egui::{self, Event, Key, Modifiers};
use objc2::{
    DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, rc::Retained,
    runtime::AnyObject, runtime::Sel, sel,
};
use objc2_app_kit::{
    NSApplication, NSDocumentController, NSEventModifierFlags, NSMenu, NSMenuItem, NSPasteboard,
    NSPasteboardTypeString, NSWindow,
};
use objc2_foundation::{NSObject, NSString, NSURL};
use suit_ui::{Mode, Order, Standing, SuitApp, theme::Choice};

const HELP: &str = "https://github.com/M-Akram-H/Suit/blob/main/docs/README.md";

/// How long macOS is left to clear its list of recent documents before it is filled
/// again. It clears when it gets round to it, and would take what is noted right after
/// with it.
const CLEARING: Duration = Duration::from_secs(1);

/// The keys a menu entry stands for, which the window is to get as if typed.
#[derive(Clone, Copy)]
enum Typed {
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    SelectAll,
}

/// What choosing a menu entry means.
#[derive(Clone)]
enum Chosen {
    Order(Order),
    Typed(Typed),
    Help,
}

struct Ivars {
    /// What each entry means, by its tag.
    entries: RefCell<Vec<Chosen>>,
    chosen: Sender<Chosen>,
    window: egui::Context,
}

define_class!(
    // SAFETY: NSObject asks nothing of the classes made from it.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "SuitMenuTarget"]
    #[ivars = Ivars]
    struct Target;

    impl Target {
        #[unsafe(method(suitChosen:))]
        fn chosen(&self, item: &NSMenuItem) {
            let entry = usize::try_from(item.tag())
                .ok()
                .and_then(|tag| self.ivars().entries.borrow().get(tag).cloned());
            match entry {
                Some(Chosen::Help) => {
                    let _ = Command::new("open").arg(HELP).spawn();
                }
                Some(entry) => {
                    let _ = self.ivars().chosen.send(entry);
                    self.ivars().window.request_repaint();
                }
                None => {}
            }
        }
    }
);

/// The entries that are greyed out or ticked as things stand.
struct Kept {
    item: Retained<NSMenuItem>,
    order: Order,
}

struct Menus {
    mtm: MainThreadMarker,
    target: Retained<Target>,
    kept: Vec<Kept>,
    open_recent: Retained<NSMenu>,
    /// How many of the entries are there for good; those after them are the recent decks.
    fixed: usize,
    shown: Option<Standing>,
    /// When the decks are to be noted for the Dock again, its list having been cleared.
    note_at: Option<Instant>,
}

impl Menus {
    fn menu(&self, title: &str) -> Retained<NSMenu> {
        let menu = NSMenu::initWithTitle(NSMenu::alloc(self.mtm), &NSString::from_str(title));
        // Suit says itself what is greyed out.
        menu.setAutoenablesItems(false);
        menu
    }

    fn under(&self, bar: &NSMenu, menu: &NSMenu) {
        let item = NSMenuItem::new(self.mtm);
        item.setTitle(&menu.title());
        item.setSubmenu(Some(menu));
        bar.addItem(&item);
    }

    fn item(&self, title: &str, action: Option<Sel>, key: &str) -> Retained<NSMenuItem> {
        // SAFETY: the actions given are AppKit's own, or `suitChosen:` of the target.
        unsafe {
            NSMenuItem::initWithTitle_action_keyEquivalent(
                NSMenuItem::alloc(self.mtm),
                &NSString::from_str(title),
                action,
                &NSString::from_str(key),
            )
        }
    }

    /// An entry of Suit's own. A capital letter as `key` means with Shift.
    fn entry(&self, menu: &NSMenu, title: &str, key: &str, chosen: Chosen) -> Retained<NSMenuItem> {
        let item = self.item(title, Some(sel!(suitChosen:)), key);
        let mut entries = self.target.ivars().entries.borrow_mut();
        item.setTag(entries.len() as isize);
        entries.push(chosen);
        // SAFETY: the target has the action, and lives as long as the menus.
        unsafe { item.setTarget(Some(&self.target as &AnyObject)) };
        menu.addItem(&item);
        item
    }

    fn order(&mut self, menu: &NSMenu, title: &str, key: &str, order: Order) {
        let item = self.entry(menu, title, key, Chosen::Order(order.clone()));
        self.kept.push(Kept { item, order });
    }

    /// An entry macOS knows what to do with.
    fn standard(&self, menu: &NSMenu, title: &str, action: Sel, key: &str) -> Retained<NSMenuItem> {
        let item = self.item(title, Some(action), key);
        menu.addItem(&item);
        item
    }

    fn separator(&self, menu: &NSMenu) {
        menu.addItem(&NSMenuItem::separatorItem(self.mtm));
    }

    /// Puts Suit's menus in place of the ones the window came with.
    fn install(mtm: MainThreadMarker, chosen: Sender<Chosen>, window: egui::Context) -> Menus {
        let target = Target::alloc(mtm).set_ivars(Ivars {
            entries: RefCell::new(Vec::new()),
            chosen,
            window,
        });
        // SAFETY: NSObject's init takes nothing.
        let target: Retained<Target> = unsafe { msg_send![super(target), init] };
        let open_recent =
            NSMenu::initWithTitle(NSMenu::alloc(mtm), &NSString::from_str("Open Recent"));
        open_recent.setAutoenablesItems(false);
        let mut menus = Menus {
            mtm,
            target,
            kept: Vec::new(),
            open_recent,
            fixed: 0,
            shown: None,
            note_at: None,
        };
        let application = NSApplication::sharedApplication(mtm);
        // Suit has one window: AppKit's entries for tabs would do nothing.
        NSWindow::setAllowsAutomaticWindowTabbing(false, mtm);
        let bar = menus.menu("");

        // The first menu carries the program's name, whatever its title says.
        let suit = menus.menu("Suit");
        menus.standard(&suit, "About Suit", sel!(orderFrontStandardAboutPanel:), "");
        menus.order(&suit, "Check for Updates…", "", Order::CheckForUpdates);
        menus.separator(&suit);
        let services = NSMenu::initWithTitle(NSMenu::alloc(mtm), &NSString::from_str("Services"));
        menus.under(&suit, &services);
        application.setServicesMenu(Some(&services));
        menus.separator(&suit);
        menus.standard(&suit, "Hide Suit", sel!(hide:), "h");
        menus
            .standard(&suit, "Hide Others", sel!(hideOtherApplications:), "h")
            .setKeyEquivalentModifierMask(
                NSEventModifierFlags::Command | NSEventModifierFlags::Option,
            );
        menus.standard(&suit, "Show All", sel!(unhideAllApplications:), "");
        menus.separator(&suit);
        menus.order(&suit, "Quit Suit", "q", Order::Quit);
        menus.under(&bar, &suit);

        let file = menus.menu("File");
        menus.order(&file, "New Deck", "n", Order::New);
        menus.order(&file, "New from a Template…", "N", Order::NewFromTemplate);
        menus.order(&file, "Open…", "o", Order::Open);
        menus.under(&file, &menus.open_recent);
        menus.order(&file, "Open the Sample Deck", "", Order::OpenSample);
        menus.separator(&file);
        menus.standard(&file, "Close Window", sel!(performClose:), "w");
        menus.separator(&file);
        menus.order(&file, "Save", "s", Order::Save);
        menus.order(&file, "Save As…", "S", Order::SaveAs);
        menus.separator(&file);
        menus.order(&file, "Library…", "", Order::Library);
        menus.order(&file, "Deck Settings…", "", Order::DeckSettings);
        menus.order(&file, "Gather Pictures", "", Order::GatherPictures);
        menus.separator(&file);
        menus.order(&file, "Export PDF…", "", Order::ExportPdf);
        menus.order(&file, "Export Website…", "", Order::ExportWebsite);
        menus.order(&file, "Export Python", "", Order::ExportPython);
        menus.under(&bar, &file);

        let edit = menus.menu("Edit");
        menus.entry(&edit, "Undo", "z", Chosen::Typed(Typed::Undo));
        menus.entry(&edit, "Redo", "Z", Chosen::Typed(Typed::Redo));
        menus.separator(&edit);
        menus.entry(&edit, "Cut", "x", Chosen::Typed(Typed::Cut));
        menus.entry(&edit, "Copy", "c", Chosen::Typed(Typed::Copy));
        menus.entry(&edit, "Paste", "v", Chosen::Typed(Typed::Paste));
        menus.order(&edit, "Delete Step", "", Order::DeleteStep);
        menus.entry(&edit, "Select All", "a", Chosen::Typed(Typed::SelectAll));
        menus.separator(&edit);
        menus.order(&edit, "Find Tools and Commands…", "k", Order::Find);
        menus.under(&bar, &edit);

        let view = menus.menu("View");
        menus.order(&view, "Build", "1", Order::Show(Mode::Build));
        menus.order(&view, "Slideshow", "2", Order::Show(Mode::Slideshow));
        menus.order(&view, "Export", "3", Order::Show(Mode::Export));
        menus.separator(&view);
        menus.order(&view, "Problems", "", Order::ToggleProblems);
        menus.separator(&view);
        menus.order(&view, "Light", "", Order::Theme(Choice::Light));
        menus.order(&view, "Dark", "", Order::Theme(Choice::Dark));
        menus.order(&view, "As the System Is", "", Order::Theme(Choice::System));
        menus.separator(&view);
        menus
            .standard(&view, "Enter Full Screen", sel!(toggleFullScreen:), "f")
            .setKeyEquivalentModifierMask(
                NSEventModifierFlags::Command | NSEventModifierFlags::Control,
            );
        menus.under(&bar, &view);

        let show = menus.menu("Slideshow");
        // F5, as in the window: AppKit's code for that key.
        menus.order(&show, "Present", "\u{F708}", Order::Present);
        if let Some(last) = menus.kept.last() {
            last.item
                .setKeyEquivalentModifierMask(NSEventModifierFlags::empty());
        }
        menus.order(&show, "Present from the Start", "", Order::PresentFromStart);
        menus.separator(&show);
        menus.order(&show, "Show My Notes", "", Order::ToggleNotes);
        menus.under(&bar, &show);

        let windows = menus.menu("Window");
        windows.setAutoenablesItems(true);
        menus.standard(&windows, "Minimize", sel!(performMiniaturize:), "m");
        menus.standard(&windows, "Zoom", sel!(performZoom:), "");
        menus.separator(&windows);
        menus.standard(&windows, "Bring All to Front", sel!(arrangeInFront:), "");
        menus.under(&bar, &windows);

        let help = menus.menu("Help");
        menus.entry(&help, "Suit Help", "", Chosen::Help);
        menus.under(&bar, &help);

        application.setMainMenu(Some(&bar));
        application.setWindowsMenu(Some(&windows));
        application.setHelpMenu(Some(&help));
        menus.fixed = menus.target.ivars().entries.borrow().len();
        menus
    }

    /// Greys out, ticks and lists as `standing` says, when that has changed.
    fn follow(&mut self, standing: Standing) {
        if self.note_at.is_some_and(|at| Instant::now() >= at) {
            self.note_at = None;
            let shown = self.shown.as_ref();
            self.note(shown.and_then(|shown| shown.recent.as_deref()));
        }
        if self.shown.as_ref() == Some(&standing) {
            return;
        }
        for Kept { item, order } in &self.kept {
            let free = !standing.presenting && !standing.asking;
            let enabled = match order {
                Order::Quit => true,
                Order::Theme(_) => !standing.presenting,
                Order::DeleteStep => free && standing.step_selected,
                Order::ExportWebsite => free && !standing.website_being_made,
                Order::CheckForUpdates => free && standing.updates_offered,
                _ => free,
            };
            item.setEnabled(enabled);
            let ticked = match order {
                Order::Show(mode) => *mode == standing.mode,
                Order::Theme(choice) => *choice == standing.theme,
                Order::ToggleProblems => standing.problems_shown,
                Order::ToggleNotes => standing.notes_shown,
                _ => false,
            };
            // NSControlStateValueOn and Off.
            item.setState(isize::from(ticked));
        }
        let before = self.shown.as_ref().and_then(|shown| shown.recent.clone());
        if self.shown.is_none() || before != standing.recent {
            self.list_recent(standing.recent.as_deref());
            self.tell_the_dock(before.as_deref(), standing.recent.as_deref());
        }
        for index in 0..self.open_recent.numberOfItems() {
            if let Some(item) = self.open_recent.itemAtIndex(index) {
                item.setEnabled(!standing.presenting && !standing.asking);
            }
        }
        self.shown = Some(standing);
    }

    /// Lists `decks` under File → Open Recent, and hands them to the Dock. With `None`,
    /// decks are not remembered in this run, and what the Dock has is left alone.
    fn list_recent(&self, decks: Option<&[PathBuf]>) {
        self.open_recent.removeAllItems();
        self.target
            .ivars()
            .entries
            .borrow_mut()
            .truncate(self.fixed);
        let Some(decks) = decks else { return };
        for deck in decks {
            let chosen = Chosen::Order(Order::OpenRecent(deck.clone()));
            let item = self.entry(&self.open_recent, &name(deck), "", chosen);
            item.setToolTip(Some(&NSString::from_str(&deck.display().to_string())));
        }
    }

    /// Has the Dock list `decks`, having listed `before` (`None` at the start, when what
    /// an earlier run left there is not known).
    fn tell_the_dock(&mut self, before: Option<&[PathBuf]>, decks: Option<&[PathBuf]>) {
        let Some(decks) = decks else { return };
        // macOS can only be told of one more document, or to forget them all.
        if before.is_none_or(|before| dropped(before, decks)) {
            let documents = NSDocumentController::sharedDocumentController(self.mtm);
            // SAFETY: the sender of this action is not used.
            unsafe { documents.clearRecentDocuments(None) };
            self.note_at = Some(Instant::now() + CLEARING);
            self.target.ivars().window.request_repaint_after(CLEARING);
        } else if self.note_at.is_none() {
            self.note(Some(decks));
        }
    }

    /// Tells macOS of `decks` as recent documents, the newest last.
    fn note(&self, decks: Option<&[PathBuf]>) {
        let documents = NSDocumentController::sharedDocumentController(self.mtm);
        for deck in decks.into_iter().flatten().rev() {
            let path = NSString::from_str(&deck.display().to_string());
            documents.noteNewRecentDocumentURL(&NSURL::fileURLWithPath(&path));
        }
    }
}

/// Whether a deck listed `before` is no longer among `decks`.
fn dropped(before: &[PathBuf], decks: &[PathBuf]) -> bool {
    before.iter().any(|deck| !decks.contains(deck))
}

fn name(deck: &Path) -> String {
    let name = deck.file_name().unwrap_or_default();
    name.to_string_lossy().into_owned()
}

/// The text on the clipboard, if there is any.
fn clipboard() -> Option<String> {
    // SAFETY: the constant is AppKit's name for plain text.
    let text = unsafe { NSPasteboardTypeString };
    let pasteboard = NSPasteboard::generalPasteboard();
    pasteboard.stringForType(text).map(|text| text.to_string())
}

/// The events the window would get if the keys for `typed` reached it.
fn event(typed: Typed) -> Option<Event> {
    let key = |key, modifiers| Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    };
    match typed {
        Typed::Undo => Some(key(Key::Z, Modifiers::COMMAND)),
        Typed::Redo => Some(key(Key::Z, Modifiers::COMMAND | Modifiers::SHIFT)),
        Typed::Cut => Some(Event::Cut),
        Typed::Copy => Some(Event::Copy),
        Typed::Paste => clipboard().map(Event::Paste),
        Typed::SelectAll => Some(key(Key::A, Modifiers::COMMAND)),
    }
}

/// Suit's window with its menus along the top of the screen.
pub struct WithMenus {
    app: SuitApp,
    /// Made with the first frame: before that, the window system has not put its own
    /// menus in place, and would put them over these.
    menus: Option<Menus>,
    send: Sender<Chosen>,
    chosen: Receiver<Chosen>,
    orders: Vec<Order>,
    window: egui::Context,
}

impl WithMenus {
    pub fn new(app: SuitApp, window: &egui::Context) -> WithMenus {
        let (send, chosen) = mpsc::channel();
        WithMenus {
            app,
            menus: None,
            send,
            chosen,
            orders: Vec::new(),
            window: window.clone(),
        }
    }
}

impl eframe::App for WithMenus {
    fn raw_input_hook(&mut self, _: &egui::Context, input: &mut egui::RawInput) {
        for chosen in self.chosen.try_iter() {
            match chosen {
                Chosen::Order(order) => self.orders.push(order),
                Chosen::Typed(typed) => input.events.extend(event(typed)),
                Chosen::Help => {}
            }
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        for order in self.orders.drain(..) {
            self.app.obey(order, ui.ctx());
        }
        self.app.ui(ui, frame);
        // AppKit's menus belong to the main thread, which is the one that draws.
        let Some(mtm) = MainThreadMarker::new() else {
            return;
        };
        let menus = self
            .menus
            .get_or_insert_with(|| Menus::install(mtm, self.send.clone(), self.window.clone()));
        menus.follow(self.app.standing());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_deck_that_is_gone_has_the_dock_start_again() {
        let decks = |names: &[&str]| names.iter().map(PathBuf::from).collect::<Vec<_>>();
        let before = decks(&["a", "b"]);
        assert!(
            !dropped(&before, &decks(&["b", "a"])),
            "only the order differs"
        );
        assert!(!dropped(&before, &decks(&["c", "a", "b"])), "one more");
        assert!(dropped(&before, &decks(&["c", "a"])), "b made way for c");
        assert!(dropped(&before, &[]));
    }
}
