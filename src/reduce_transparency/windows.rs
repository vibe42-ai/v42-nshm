use std::cell::OnceCell;

use windows::{
    Foundation::TypedEventHandler,
    UI::ViewManagement::UISettings,
    core::{IInspectable, Ref},
};

thread_local! {
    /// One `UISettings` per UI thread, created on first use; `None` if WinRT
    /// is unavailable.
    static UI_SETTINGS: OnceCell<Option<UISettings>> = const { OnceCell::new() };
}

fn init_ui_settings() -> Option<UISettings> {
    let settings = UISettings::new().ok()?;
    let handler = TypedEventHandler::<UISettings, IInspectable>::new(
        |sender: Ref<UISettings>, _: Ref<IInspectable>| {
            if let Some(s) = sender.as_ref()
                && let Ok(on) = s.AdvancedEffectsEnabled()
            {
                super::notify_change(!on);
            }
            Ok(())
        },
    );
    let _ = settings.AdvancedEffectsEnabledChanged(&handler);
    Some(settings)
}

pub(super) fn read() -> bool {
    UI_SETTINGS.with(|cell| {
        cell.get_or_init(init_ui_settings)
            .as_ref()
            .and_then(|s| s.AdvancedEffectsEnabled().ok())
            .is_some_and(|on| !on)
    })
}

pub(super) fn ensure_watching() {
    UI_SETTINGS.with(|cell| {
        let _ = cell.get_or_init(init_ui_settings);
    });
}
