use std::cell::OnceCell;

use wasm_bindgen::{JsCast, closure::Closure};
use web_sys::{MediaQueryList, MediaQueryListEvent};

const QUERY: &str = "(prefers-reduced-transparency: reduce)";

struct WebWatcher {
    mql: MediaQueryList,
    #[allow(dead_code)]
    listener: Closure<dyn FnMut(MediaQueryListEvent)>,
}

thread_local! {
    static WATCHER: OnceCell<Option<WebWatcher>> = const { OnceCell::new() };
}

fn init_watcher() -> Option<WebWatcher> {
    let mql = web_sys::window()?.match_media(QUERY).ok().flatten()?;
    let listener = Closure::<dyn FnMut(MediaQueryListEvent)>::new(|event: MediaQueryListEvent| {
        super::notify_change(event.matches());
    });
    let _ = mql.add_event_listener_with_callback("change", listener.as_ref().unchecked_ref());
    Some(WebWatcher { mql, listener })
}

pub(super) fn read() -> bool {
    WATCHER.with(|cell| {
        cell.get_or_init(init_watcher)
            .as_ref()
            .is_some_and(|w| w.mql.matches())
    })
}

pub(super) fn ensure_watching() {
    WATCHER.with(|cell| {
        let _ = cell.get_or_init(init_watcher);
    });
}
