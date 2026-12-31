//! On a Mac a deck opened from the Finder does not come as an argument: the system starts
//! Suit (or wakes the Suit that is running) and sends it an Apple event naming the files.
//! Without someone to take it, macOS answers for Suit that it cannot open them. So Suit
//! takes that event as soon as it may (when the application is about to finish launching,
//! after AppKit has put its own handlers in place) and passes the files to the window.
//!
//! Talking to AppKit is `unsafe` in Rust: this file and `mac_menu.rs` are the ones of Suit
//! allowed it.

#![allow(unsafe_code)]

use std::{
    path::PathBuf,
    sync::{
        Mutex, OnceLock,
        mpsc::{self, Receiver, Sender},
    },
};

use eframe::egui;
use objc2::{AnyThread, define_class, msg_send, rc::Retained, runtime::NSObject, sel};
use objc2_foundation::{
    NSAppleEventDescriptor, NSAppleEventManager, NSNotification, NSNotificationCenter, ns_string,
};

/// Apple's four-letter codes of the event: the core suite's "open documents", and the
/// parameter that holds the files.
const CORE_EVENTS: u32 = u32::from_be_bytes(*b"aevt");
const OPEN_DOCUMENTS: u32 = u32::from_be_bytes(*b"odoc");
const DIRECT_OBJECT: u32 = u32::from_be_bytes(*b"----");

/// Where the files go, and the window to wake when they come, once it is open.
static FILES: OnceLock<Mutex<Sender<PathBuf>>> = OnceLock::new();
static WINDOW: OnceLock<egui::Context> = OnceLock::new();

define_class!(
    // SAFETY: NSObject asks nothing of the classes made from it, and this one keeps no
    // state of its own.
    #[unsafe(super(NSObject))]
    #[name = "SuitOpener"]
    struct Opener;

    impl Opener {
        #[unsafe(method(applicationWillFinishLaunching:))]
        fn will_finish_launching(&self, _: &NSNotification) {
            let manager = NSAppleEventManager::sharedAppleEventManager();
            // SAFETY: the selector names a method of this object, with the arguments
            // NSAppleEventManager passes; the object lives as long as the program.
            let () = unsafe {
                msg_send![
                    &*manager,
                    setEventHandler: self,
                    andSelector: sel!(openDocuments:withReplyEvent:),
                    forEventClass: CORE_EVENTS,
                    andEventID: OPEN_DOCUMENTS
                ]
            };
        }

        #[unsafe(method(openDocuments:withReplyEvent:))]
        fn open_documents(&self, event: &NSAppleEventDescriptor, _: &NSAppleEventDescriptor) {
            let files: Option<Retained<NSAppleEventDescriptor>> =
                unsafe { msg_send![event, paramDescriptorForKeyword: DIRECT_OBJECT] };
            let Some(files) = files else { return };
            // Mostly a list of files; one file may come as it is.
            let count = files.numberOfItems();
            let each: Vec<Retained<NSAppleEventDescriptor>> = match count {
                0 => vec![files],
                _ => (1..=count)
                    .filter_map(|index| files.descriptorAtIndex(index))
                    .collect(),
            };
            let paths = each
                .iter()
                .filter_map(|file| file.fileURLValue())
                .filter_map(|url| url.path())
                .map(|path| PathBuf::from(path.to_string()));
            if let Some(files) = FILES.get()
                && let Ok(files) = files.lock()
            {
                for path in paths {
                    let _ = files.send(path);
                }
            }
            if let Some(window) = WINDOW.get() {
                window.request_repaint();
            }
        }
    }
);

/// Starts listening for decks opened from the Finder, and gives what is heard. To be
/// called once, before the window opens.
pub fn files_opened() -> Receiver<PathBuf> {
    let (send, receive) = mpsc::channel();
    let _ = FILES.set(Mutex::new(send));
    let opener: Retained<Opener> = unsafe { msg_send![Opener::alloc(), init] };
    let centre = NSNotificationCenter::defaultCenter();
    // SAFETY: the selector names a method of the observer that takes a notification. The
    // notification centre does not keep its observers alive, so this one is kept for as
    // long as the program runs.
    unsafe {
        centre.addObserver_selector_name_object(
            &opener,
            sel!(applicationWillFinishLaunching:),
            Some(ns_string!("NSApplicationWillFinishLaunchingNotification")),
            None,
        );
    }
    std::mem::forget(opener);
    receive
}

/// Wakes `window` whenever a deck comes from the Finder.
pub fn wake(window: &egui::Context) {
    let _ = WINDOW.set(window.clone());
}

/// Whether Suit runs from Suit.app, whose own icon the Dock then shows.
pub fn in_its_app() -> bool {
    std::env::current_exe().is_ok_and(|exe| {
        exe.parent()
            .is_some_and(|folder| folder.ends_with("Contents/MacOS"))
    })
}
