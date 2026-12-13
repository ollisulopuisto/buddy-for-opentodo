//! Keeping Buddy out of the Dock on macOS, for those who want it only in
//! the menu bar. The tray icon stays either way; this only chooses whether
//! the Dock and the app switcher also show Buddy.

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
