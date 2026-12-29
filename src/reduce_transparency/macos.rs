use std::{ptr::NonNull, sync::OnceLock};

use block2::RcBlock;
use objc2::{rc::Retained, runtime::ProtocolObject};
use objc2_app_kit::{NSWorkspace, NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification};
use objc2_foundation::{NSNotification, NSObjectProtocol, NSOperationQueue};

struct ObserverToken(#[allow(dead_code)] Retained<ProtocolObject<dyn NSObjectProtocol>>);

// SAFETY: The observer token is retained for the lifetime of the process in a
// OnceLock and never mutated or dereferenced from another thread.
unsafe impl Send for ObserverToken {}
unsafe impl Sync for ObserverToken {}

static OBSERVER: OnceLock<ObserverToken> = OnceLock::new();

pub(super) fn read() -> bool {
    NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceTransparency()
}

pub(super) fn ensure_watching() {
    OBSERVER.get_or_init(|| {
        let workspace = NSWorkspace::sharedWorkspace();
        let queue = NSOperationQueue::mainQueue();
        let block = RcBlock::new(|_note: NonNull<NSNotification>| {
            super::notify_change(read());
        });
        // SAFETY: `NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification`
        // is an immutable AppKit constant and `block` lives as long as the
        // returned observer token.
        let token = unsafe {
            workspace
                .notificationCenter()
                .addObserverForName_object_queue_usingBlock(
                    Some(NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification),
                    None,
                    Some(&queue),
                    &block,
                )
        };
        ObserverToken(token)
    });
}
