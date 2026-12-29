use std::{ptr::NonNull, sync::OnceLock};

use block2::RcBlock;
use objc2::{rc::Retained, runtime::ProtocolObject};
use objc2_foundation::{NSNotification, NSNotificationCenter, NSObjectProtocol, NSOperationQueue};
use objc2_ui_kit::{
    UIAccessibilityIsReduceTransparencyEnabled,
    UIAccessibilityReduceTransparencyStatusDidChangeNotification,
};

struct ObserverToken(#[allow(dead_code)] Retained<ProtocolObject<dyn NSObjectProtocol>>);

// SAFETY: The observer token is retained for the lifetime of the process in a
// OnceLock and never mutated or dereferenced from another thread.
unsafe impl Send for ObserverToken {}
unsafe impl Sync for ObserverToken {}

static OBSERVER: OnceLock<ObserverToken> = OnceLock::new();

pub(super) fn read() -> bool {
    UIAccessibilityIsReduceTransparencyEnabled()
}

pub(super) fn ensure_watching() {
    OBSERVER.get_or_init(|| {
        let queue = NSOperationQueue::mainQueue();
        let block = RcBlock::new(|_note: NonNull<NSNotification>| {
            super::notify_change(read());
        });
        // SAFETY: `UIAccessibilityReduceTransparencyStatusDidChangeNotification`
        // is an immutable UIKit constant and `block` lives as long as the
        // returned observer token.
        let token = unsafe {
            NSNotificationCenter::defaultCenter().addObserverForName_object_queue_usingBlock(
                Some(UIAccessibilityReduceTransparencyStatusDidChangeNotification),
                None,
                Some(&queue),
                &block,
            )
        };
        ObserverToken(token)
    });
}
