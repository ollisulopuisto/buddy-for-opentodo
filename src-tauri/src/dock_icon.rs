//! Keeping Buddy out of the Dock on macOS, for those who want it only in
//! the menu bar. The tray icon stays either way; this only chooses whether
//! the Dock and the app switcher also show Buddy.

use tauri::{AppHandle, WebviewWindow};

use crate::desktop;

const SETTING: &str = "dock-icon.txt";

/// The saved choice: only the exact word hides the icon, so a missing or
/// damaged file keeps the Dock icon people can find Buddy by.
fn hidden(saved: Option<&str>) -> bool {
    saved == Some("hidden")
}

pub fn preferred(app: &AppHandle) -> bool {
    hidden(desktop::read_setting(app, SETTING).as_deref())
}

/// Applies the saved choice. Accessory is the menu-bar-only policy: no Dock
/// icon and no place in the app switcher, while windows can still be shown
/// and focused from the tray and the shortcuts.
pub fn apply(app: &AppHandle) {
    #[cfg(target_os = "macos")]
    let _ = app.set_activation_policy(if preferred(app) {
        tauri::ActivationPolicy::Accessory
    } else {
        tauri::ActivationPolicy::Regular
    });
    #[cfg(not(target_os = "macos"))]
    let _ = app;
}

#[tauri::command]
pub fn get_hide_dock_icon(app: AppHandle, window: WebviewWindow) -> Result<bool, String> {
    desktop::require_capture_window(&window)?;
    Ok(preferred(&app))
}

#[tauri::command]
pub fn set_hide_dock_icon(
    app: AppHandle,
    window: WebviewWindow,
    hide: bool,
) -> Result<bool, String> {
    desktop::require_capture_window(&window)?;
    desktop::write_setting(&app, SETTING, if hide { "hidden" } else { "shown" })?;
    apply(&app);
    Ok(preferred(&app))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_saved_word_hides_the_dock_icon() {
        assert!(hidden(Some("hidden")));
        assert!(!hidden(Some("shown")));
        assert!(!hidden(Some("")));
        assert!(!hidden(Some("Hidden")));
        assert!(!hidden(None));
    }
}
