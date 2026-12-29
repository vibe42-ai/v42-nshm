//! `ReduceTransparency` (feature `reduce-transparency`): live OS/browser
//! Reduce Transparency accessibility setting.
//!
//! - macOS: `NSWorkspace.accessibilityDisplayShouldReduceTransparency`
//! - iOS: `UIAccessibilityIsReduceTransparencyEnabled`
//! - Windows: `!UISettings.AdvancedEffectsEnabled` (`AdvancedEffectsEnabledChanged`)
//! - Web: `prefers-reduced-transparency: reduce`
//! - Linux / Android: `false`

#[cfg(all(
    not(target_os = "macos"),
    not(target_os = "ios"),
    not(target_os = "windows"),
    not(target_arch = "wasm32"),
))]
mod fallback;
#[cfg(target_os = "ios")]
mod ios;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_arch = "wasm32")]
mod web;
#[cfg(target_os = "windows")]
mod windows;

#[cfg(all(
    not(target_os = "macos"),
    not(target_os = "ios"),
    not(target_os = "windows"),
    not(target_arch = "wasm32"),
))]
use fallback as platform;
#[cfg(target_os = "ios")]
use ios as platform;
#[cfg(target_os = "macos")]
use macos as platform;
#[cfg(target_arch = "wasm32")]
use web as platform;
#[cfg(target_os = "windows")]
use windows as platform;

use std::{
    collections::BTreeMap,
    sync::{
        Arc, Mutex, OnceLock,
        atomic::{AtomicU64, Ordering},
    },
    task::{Poll, Waker},
};

use nsh_core::prelude::*;

type Listener = Arc<dyn Fn(bool) + Send + Sync>;

struct HubState {
    last: Option<bool>,
    listeners: BTreeMap<u64, Listener>,
}

struct Hub {
    next_id: AtomicU64,
    state: Mutex<HubState>,
}

impl Hub {
    fn new() -> Self {
        Self {
            next_id: AtomicU64::new(1),
            state: Mutex::new(HubState {
                last: None,
                listeners: BTreeMap::new(),
            }),
        }
    }

    fn subscribe(&self, listener: Listener) -> u64 {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        state.listeners.insert(id, listener);
        id
    }

    fn unsubscribe(&self, id: u64) {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        state.listeners.remove(&id);
    }

    fn seed(&self, value: bool) {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if state.last.is_none() {
            state.last = Some(value);
        }
    }

    fn notify(&self, value: bool) {
        let targets: Vec<Listener> = {
            let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
            if state.last == Some(value) {
                return;
            }
            state.last = Some(value);
            state.listeners.values().cloned().collect()
        };
        for listener in targets {
            listener(value);
        }
    }
}

fn hub() -> &'static Hub {
    static HUB: OnceLock<Hub> = OnceLock::new();
    HUB.get_or_init(Hub::new)
}

#[allow(dead_code)]
pub(super) fn notify_change(value: bool) {
    hub().notify(value);
}

/// Active subscription returned by [`watch`]. Dropping it unsubscribes.
#[must_use = "dropping the subscription stops watching"]
pub struct Subscription {
    id: Option<u64>,
}

impl Subscription {
    /// Stops watching immediately.
    pub fn stop(mut self) {
        if let Some(id) = self.id.take() {
            hub().unsubscribe(id);
        }
    }
}

impl Drop for Subscription {
    fn drop(&mut self) {
        if let Some(id) = self.id.take() {
            hub().unsubscribe(id);
        }
    }
}

/// Whether the user currently prefers reduced transparency.
pub fn enabled() -> bool {
    let value = platform::read();
    hub().seed(value);
    value
}

/// Subscribes to live changes of the OS/browser Reduce Transparency setting.
/// The callback only fires when the effective boolean value changes.
pub fn watch(on_change: impl Fn(bool) + Send + Sync + 'static) -> Subscription {
    let current = platform::read();
    hub().seed(current);
    platform::ensure_watching();
    let id = hub().subscribe(Arc::new(on_change));
    Subscription { id: Some(id) }
}

/// Bridges cross-thread OS change events (e.g. Windows WinRT worker callbacks)
/// onto the JS/NSH async executor cleanly without extra runtime dependencies.
struct BridgeState {
    pending: Option<bool>,
    stopped: bool,
    waker: Option<Waker>,
}

struct WatchBridge {
    state: Mutex<BridgeState>,
}

impl WatchBridge {
    fn new() -> Self {
        Self {
            state: Mutex::new(BridgeState {
                pending: None,
                stopped: false,
                waker: None,
            }),
        }
    }

    fn push(&self, value: bool) {
        let waker = {
            let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
            if st.stopped {
                return;
            }
            st.pending = Some(value);
            st.waker.take()
        };
        if let Some(w) = waker {
            w.wake();
        }
    }

    fn stop(&self) {
        let waker = {
            let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
            st.stopped = true;
            st.waker.take()
        };
        if let Some(w) = waker {
            w.wake();
        }
    }

    async fn next(&self) -> Option<bool> {
        std::future::poll_fn(|cx| {
            let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(value) = st.pending.take() {
                return Poll::Ready(Some(value));
            }
            if st.stopped {
                return Poll::Ready(None);
            }
            st.waker = Some(cx.waker().clone());
            Poll::Pending
        })
        .await
    }
}

/// JS/TS namespace exposed under `"v42-nshm"`.
#[module]
pub struct ReduceTransparency;

#[module]
impl ReduceTransparency {
    /// Returns whether the user currently prefers reduced transparency.
    pub fn enabled() -> bool {
        crate::reduce_transparency::enabled()
    }

    /// Watches live changes to the Reduce Transparency accessibility setting.
    /// Returns a function that stops watching (also cleaned up with the current
    /// reactive owner).
    pub fn watch(#[args(enabled)] listener: Callback<bool>, cx: CallCx<'_>) -> Stop {
        let current = crate::reduce_transparency::enabled();
        let bridge = Arc::new(WatchBridge::new());
        let push_bridge = bridge.clone();
        let sub = crate::reduce_transparency::watch(move |next| {
            push_bridge.push(next);
        });
        let after = platform::read();
        if after != current {
            notify_change(after);
        }

        let cleanup_bridge = bridge.clone();
        let cleanup = cx.on_cleanup(move || {
            cleanup_bridge.stop();
        });

        let task_bridge = bridge.clone();
        cx.start(async move {
            let _sub = sub;
            while let Some(next) = task_bridge.next().await {
                listener.post(next);
            }
            cleanup.release();
        });

        Stop::new(move || {
            bridge.stop();
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    #[test]
    fn hub_deduplicates_and_unsubscribes() {
        let h = Hub::new();
        let calls = Arc::new(AtomicUsize::new(0));
        let last = Arc::new(Mutex::new(None));

        let c = calls.clone();
        let l = last.clone();
        let id = h.subscribe(Arc::new(move |v| {
            c.fetch_add(1, Ordering::SeqCst);
            *l.lock().unwrap() = Some(v);
        }));

        h.seed(false);
        h.notify(false);
        assert_eq!(calls.load(Ordering::SeqCst), 0);

        h.notify(true);
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert_eq!(*last.lock().unwrap(), Some(true));

        h.notify(true);
        assert_eq!(calls.load(Ordering::SeqCst), 1);

        h.unsubscribe(id);
        h.notify(false);
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }
}
