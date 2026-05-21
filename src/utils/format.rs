use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};

/// creates a helper navigation message/instruction for the purpose of being displayed
pub fn create_navigation_message(event_controls: Vec<(Event, String)>) -> String {
    let mut parts = Vec::new();
    for (event, desc) in event_controls {
        let key_str = match event {
            Event::Key(KeyEvent {
                code, modifiers, ..
            }) => {
                let mut mod_str = String::new();
                if modifiers.contains(KeyModifiers::CONTROL) {
                    mod_str.push_str("Ctrl+");
                }
                if modifiers.contains(KeyModifiers::ALT) {
                    mod_str.push_str("Alt+");
                }
                if modifiers.contains(KeyModifiers::SHIFT) {
                    mod_str.push_str("Shift+");
                }
                let key = match code {
                    KeyCode::Char(c) => format!("'{}'", c),
                    KeyCode::Enter => "Enter".to_string(),
                    KeyCode::Esc => "Esc".to_string(),
                    KeyCode::Tab => "Tab".to_string(),
                    KeyCode::Backspace => "Backspace".to_string(),
                    KeyCode::Left => "←".to_string(),
                    KeyCode::Right => "→".to_string(),
                    KeyCode::Up => "↑".to_string(),
                    KeyCode::Down => "↓".to_string(),
                    other => format!("{:?}", other),
                };
                format!("{}{}", mod_str, key)
            }
            // You can add more event types if needed
            _ => format!("{:?}", event),
        };
        parts.push(format!("{}: {}", key_str, desc));
    }
    parts.join(" | ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};

    #[test]
    fn test_single_char_key() {
        let msg = create_navigation_message(vec![(
            Event::Key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE)),
            "Quit".to_string(),
        )]);
        assert_eq!(msg, "'q': Quit");
    }

    #[test]
    fn test_multiple_keys() {
        let msg = create_navigation_message(vec![
            (
                Event::Key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE)),
                "Quit".to_string(),
            ),
            (
                Event::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
                "Cancel".to_string(),
            ),
            (
                Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
                "Select".to_string(),
            ),
        ]);
        assert_eq!(msg, "'q': Quit | Esc: Cancel | Enter: Select");
    }

    #[test]
    fn test_arrow_keys() {
        let msg = create_navigation_message(vec![
            (
                Event::Key(KeyEvent::new(KeyCode::Up, KeyModifiers::NONE)),
                "Up".to_string(),
            ),
            (
                Event::Key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)),
                "Down".to_string(),
            ),
            (
                Event::Key(KeyEvent::new(KeyCode::Left, KeyModifiers::NONE)),
                "Left".to_string(),
            ),
            (
                Event::Key(KeyEvent::new(KeyCode::Right, KeyModifiers::NONE)),
                "Right".to_string(),
            ),
        ]);
        assert_eq!(msg, "↑: Up | ↓: Down | ←: Left | →: Right");
    }

    #[test]
    fn test_tab_and_backspace() {
        let msg = create_navigation_message(vec![
            (
                Event::Key(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE)),
                "Tab".to_string(),
            ),
            (
                Event::Key(KeyEvent::new(KeyCode::Backspace, KeyModifiers::NONE)),
                "Back".to_string(),
            ),
        ]);
        assert_eq!(msg, "Tab: Tab | Backspace: Back");
    }

    #[test]
    fn test_other_keycodes() {
        let msg = create_navigation_message(vec![
            (
                Event::Key(KeyEvent::new(KeyCode::F(5), KeyModifiers::NONE)),
                "F5".to_string(),
            ),
            (
                Event::Key(KeyEvent::new(KeyCode::Home, KeyModifiers::NONE)),
                "Home".to_string(),
            ),
        ]);
        assert_eq!(msg, "F(5): F5 | Home: Home");
    }

    #[test]
    fn test_non_key_event() {
        let msg = create_navigation_message(vec![(Event::Resize(80, 24), "Resize".to_string())]);
        assert_eq!(msg, "Resize(80, 24): Resize");
    }

    #[test]
    fn test_empty_input() {
        let msg = create_navigation_message(vec![]);
        assert_eq!(msg, "");
    }

    #[test]
    fn test_ctrl_modifier() {
        let msg = create_navigation_message(vec![(
            Event::Key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)),
            "Copy".to_string(),
        )]);
        assert_eq!(msg, "Ctrl+'c': Copy");
    }

    #[test]
    fn test_alt_modifier() {
        let msg = create_navigation_message(vec![(
            Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::ALT)),
            "Alt Select".to_string(),
        )]);
        assert_eq!(msg, "Alt+Enter: Alt Select");
    }

    #[test]
    fn test_shift_modifier() {
        let msg = create_navigation_message(vec![(
            Event::Key(KeyEvent::new(KeyCode::Tab, KeyModifiers::SHIFT)),
            "Shift Tab".to_string(),
        )]);
        assert_eq!(msg, "Shift+Tab: Shift Tab");
    }

    #[test]
    fn test_multiple_modifiers() {
        let msg = create_navigation_message(vec![(
            Event::Key(KeyEvent::new(
                KeyCode::Char('x'),
                KeyModifiers::CONTROL | KeyModifiers::ALT,
            )),
            "Special".to_string(),
        )]);
        assert_eq!(msg, "Ctrl+Alt+'x': Special");
    }

    #[test]
    fn test_all_modifiers() {
        let msg = create_navigation_message(vec![(
            Event::Key(KeyEvent::new(
                KeyCode::Char('z'),
                KeyModifiers::CONTROL | KeyModifiers::ALT | KeyModifiers::SHIFT,
            )),
            "Super Special".to_string(),
        )]);
        assert_eq!(msg, "Ctrl+Alt+Shift+'z': Super Special");
    }
}
