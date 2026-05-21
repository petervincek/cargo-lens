use std::ops::ControlFlow;

use color_eyre::eyre::Result;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{
    layout::Alignment,
    style::{Color, Style},
    widgets::{Block, Borders, Paragraph, Widget},
};

use crate::components::common::EventHandler;

/// The `TextInput` struct represents a single-line text input widget with cursor, selection, and clipboard support.
#[derive(Debug, Clone)]
pub struct TextInput {
    buffer: String,         // string buffer to hold the state for the input
    cursor_position: usize, // track the cursor position
    cursor: char,
    selection_start: Option<usize>, // None if no selection
    clipboard: Option<String>,      // For copy/paste
    focused: bool,                  // For visual feedback
}

impl TextInput {
    /// Creates a new `TextInput` widget initialized with the given text.
    ///
    /// # Arguments
    /// * `text` - The initial text to populate the input buffer.
    pub fn new(text: String) -> Self {
        let length = text.len();
        TextInput {
            buffer: text,
            cursor_position: length,
            cursor: '|',
            selection_start: None,
            clipboard: None,
            focused: true,
        }
    }

    pub fn get_buffer(&self) -> String {
        self.buffer.clone()
    }
}

impl Widget for &TextInput {
    /// Renders the `TextInput` widget, displaying the buffer and cursor, with a highlighted border if focused.
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        let border_style = if self.focused {
            Style::default().fg(Color::Yellow)
        } else {
            Style::default()
        };

        let mut display_buffer = self.buffer.clone();
        display_buffer.insert(self.cursor_position, self.cursor);
        let paragraph = Paragraph::new(display_buffer)
            .alignment(Alignment::Left)
            .block(
                Block::new()
                    .borders(Borders::all())
                    .border_style(border_style),
            );
        paragraph.render(area, buf);
    }
}

impl EventHandler<Option<String>, ()> for TextInput {
    /// Returns a vector of (Event, description) tuples for navigation/help display for the input widget.
    fn get_event_controls(&self) -> Vec<(Event, String)> {
        let mut event_controls = Vec::new();
        event_controls.push((
            Event::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::empty())),
            String::from("Cancel/Exit input"),
        ));
        event_controls.push((
            Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::empty())),
            String::from("Confirm input"),
        ));
        event_controls.push((
            Event::Key(KeyEvent::new(KeyCode::Left, KeyModifiers::empty())),
            String::from("Move cursor left"),
        ));
        event_controls.push((
            Event::Key(KeyEvent::new(KeyCode::Left, KeyModifiers::SHIFT)),
            String::from("Select left"),
        ));
        event_controls.push((
            Event::Key(KeyEvent::new(KeyCode::Right, KeyModifiers::empty())),
            String::from("Move cursor right"),
        ));
        event_controls.push((
            Event::Key(KeyEvent::new(KeyCode::Right, KeyModifiers::SHIFT)),
            String::from("Select right"),
        ));
        event_controls.push((
            Event::Key(KeyEvent::new(KeyCode::Backspace, KeyModifiers::empty())),
            String::from("Delete character before cursor"),
        ));
        event_controls.push((
            Event::Key(KeyEvent::new(KeyCode::Delete, KeyModifiers::empty())),
            String::from("Delete character after cursor"),
        ));
        event_controls.push((
            Event::Key(KeyEvent::new(KeyCode::Home, KeyModifiers::empty())),
            String::from("Move cursor to start"),
        ));
        event_controls.push((
            Event::Key(KeyEvent::new(KeyCode::End, KeyModifiers::empty())),
            String::from("Move cursor to end"),
        ));
        event_controls.push((
            Event::Key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)),
            String::from("Copy selection"),
        ));
        event_controls.push((
            Event::Key(KeyEvent::new(KeyCode::Char('v'), KeyModifiers::CONTROL)),
            String::from("Paste clipboard"),
        ));
        // Generic character input (not shown as a specific key)
        event_controls.push((
            Event::Key(KeyEvent::new(KeyCode::Char('a'), KeyModifiers::empty())),
            String::from("Type character"),
        ));
        event_controls
    }

    /// Handles keyboard and mouse events for the input widget, supporting navigation, editing, selection, and clipboard.
    ///
    /// # Arguments
    /// * `event` - The input event to handle.
    ///
    /// # Returns
    /// * `ControlFlow` indicating whether to continue editing, cancel, or return the input value.
    fn handle_event(
        &mut self,
        event: crossterm::event::Event,
    ) -> Result<ControlFlow<Option<String>>> {
        match event {
            // handle all the key events for our input widget
            Event::Key(key_event) => match (key_event.code, key_event.modifiers) {
                (KeyCode::Esc, _) => {
                    // return from the input widget, ESC is sort of cancelation of the update
                    // so do not return anything
                    return Ok(ControlFlow::Break(None));
                }
                (KeyCode::Enter, _) => {
                    // return from the input widget, ENTER is confirmation of the update
                    // so return the updated value from the input, so it can be used
                    return Ok(ControlFlow::Break(Some(self.buffer.clone())));
                }
                (KeyCode::Left, _) => {
                    if key_event.modifiers.contains(KeyModifiers::SHIFT) {
                        if self.selection_start.is_none() {
                            self.selection_start = Some(self.cursor_position);
                        }
                    } else {
                        self.selection_start = None;
                    }
                    // move the cursor to the left (if the move is possible)
                    if self.cursor_position > 0 {
                        self.cursor_position = self.cursor_position - 1;
                    }
                }
                (KeyCode::Right, _) => {
                    if key_event.modifiers.contains(KeyModifiers::SHIFT) {
                        if self.selection_start.is_none() {
                            self.selection_start = Some(self.cursor_position);
                        }
                    } else {
                        self.selection_start = None;
                    }
                    // move the cursor to the right (if the move is possible)
                    if self.cursor_position < self.buffer.len() {
                        self.cursor_position = self.cursor_position + 1;
                    }
                }
                (KeyCode::Backspace, _) => {
                    // remove/delete the character before the cursor position (if possible)
                    if self.cursor_position > 0 {
                        self.buffer.remove(self.cursor_position - 1);
                        self.cursor_position = self.cursor_position - 1;
                    }
                }
                (KeyCode::Delete, _) => {
                    // remove/delete the character after the cursor position (if possible)
                    if self.cursor_position < self.buffer.len() {
                        self.buffer.remove(self.cursor_position);
                    }
                }
                (KeyCode::Home, _) => {
                    self.cursor_position = 0;
                }
                (KeyCode::End, _) => {
                    self.cursor_position = self.buffer.len();
                }
                (KeyCode::Char(c), KeyModifiers::NONE) => {
                    // if it is anything else (alpha numeric values) then update the string
                    let (split_0, split_1) = self.buffer.split_at(self.cursor_position);
                    self.buffer = format!("{}{}{}", split_0, c, split_1);
                    self.cursor_position = self.cursor_position + 1;
                }
                (KeyCode::Char('c'), KeyModifiers::CONTROL) => {
                    if let Some(start) = self.selection_start {
                        let (a, b) = (
                            start.min(self.cursor_position),
                            start.max(self.cursor_position),
                        );
                        if a != b {
                            self.clipboard = Some(self.buffer[a..b].to_string());
                        }
                    }
                }
                (KeyCode::Char('v'), KeyModifiers::CONTROL) => {
                    if let Some(ref clip) = self.clipboard {
                        let (split_0, split_1) = self.buffer.split_at(self.cursor_position);
                        self.buffer = format!("{}{}{}", split_0, clip, split_1);
                        self.cursor_position += clip.len();
                    }
                }
                _ => {
                    // ignore anything else for now
                }
            },
            // handle all the mouse events for our input widget
            Event::Mouse(_mouse_event) => {}
            _ => {}
        }
        Ok(ControlFlow::Continue(()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
    use std::ops::ControlFlow;

    #[test]
    fn test_text_input_new_sets_initial_state() {
        let input = TextInput::new("hello".to_string());
        assert_eq!(input.buffer, "hello");
        assert_eq!(input.cursor_position, 5);
        assert_eq!(input.cursor, '|');
        assert!(input.selection_start.is_none());
        assert!(input.clipboard.is_none());
        assert!(input.focused);
    }

    #[test]
    fn test_text_input_render_does_not_panic() {
        use ratatui::{layout::Rect, prelude::Buffer};
        let input = TextInput::new("test".to_string());
        let area = Rect::new(0, 0, 10, 1);
        let mut buf = Buffer::empty(area);
        (&input).render(area, &mut buf);
    }

    #[test]
    fn test_handle_event_insert_char() {
        let mut input = TextInput::new("abc".to_string());
        let _ = input.handle_event(Event::Key(KeyEvent::new(
            KeyCode::Char('d'),
            KeyModifiers::empty(),
        )));
        assert_eq!(input.buffer, "abcd");
        assert_eq!(input.cursor_position, 4);
    }

    #[test]
    fn test_handle_event_backspace() {
        let mut input = TextInput::new("abc".to_string());
        input.cursor_position = 2;
        let _ = input.handle_event(Event::Key(KeyEvent::new(
            KeyCode::Backspace,
            KeyModifiers::empty(),
        )));
        assert_eq!(input.buffer, "ac");
        assert_eq!(input.cursor_position, 1);
    }

    #[test]
    fn test_handle_event_delete() {
        let mut input = TextInput::new("abc".to_string());
        input.cursor_position = 1;
        let _ = input.handle_event(Event::Key(KeyEvent::new(
            KeyCode::Delete,
            KeyModifiers::empty(),
        )));
        assert_eq!(input.buffer, "ac");
        assert_eq!(input.cursor_position, 1);
    }

    #[test]
    fn test_handle_event_left_right() {
        let mut input = TextInput::new("abc".to_string());
        input.cursor_position = 2;
        let _ = input.handle_event(Event::Key(KeyEvent::new(
            KeyCode::Left,
            KeyModifiers::empty(),
        )));
        assert_eq!(input.cursor_position, 1);
        let _ = input.handle_event(Event::Key(KeyEvent::new(
            KeyCode::Right,
            KeyModifiers::empty(),
        )));
        assert_eq!(input.cursor_position, 2);
    }

    #[test]
    fn test_handle_event_home_end() {
        let mut input = TextInput::new("abc".to_string());
        input.cursor_position = 2;
        let _ = input.handle_event(Event::Key(KeyEvent::new(
            KeyCode::Home,
            KeyModifiers::empty(),
        )));
        assert_eq!(input.cursor_position, 0);
        let _ = input.handle_event(Event::Key(KeyEvent::new(
            KeyCode::End,
            KeyModifiers::empty(),
        )));
        assert_eq!(input.cursor_position, 3);
    }

    #[test]
    fn test_handle_event_copy_paste() {
        let mut input = TextInput::new("abcdef".to_string());
        input.cursor_position = 2;
        input.selection_start = Some(0);
        let _ = input.handle_event(Event::Key(KeyEvent::new(
            KeyCode::Char('c'),
            KeyModifiers::CONTROL,
        )));
        assert_eq!(input.clipboard, Some("ab".to_string()));
        input.cursor_position = 6;
        let _ = input.handle_event(Event::Key(KeyEvent::new(
            KeyCode::Char('v'),
            KeyModifiers::CONTROL,
        )));
        assert_eq!(input.buffer, "abcdefab");
        assert_eq!(input.cursor_position, 8);
    }

    #[test]
    fn test_handle_event_esc_and_enter() {
        let mut input = TextInput::new("abc".to_string());
        // Esc should break with None
        let result = input
            .handle_event(Event::Key(KeyEvent::new(
                KeyCode::Esc,
                KeyModifiers::empty(),
            )))
            .unwrap();
        match result {
            ControlFlow::Break(None) => {}
            _ => panic!("Expected ControlFlow::Break(None)"),
        }
        // Enter should break with Some(buffer)
        let mut input2 = TextInput::new("xyz".to_string());
        let result2 = input2
            .handle_event(Event::Key(KeyEvent::new(
                KeyCode::Enter,
                KeyModifiers::empty(),
            )))
            .unwrap();
        match result2 {
            ControlFlow::Break(Some(val)) => assert_eq!(val, "xyz"),
            _ => panic!("Expected ControlFlow::Break(Some)"),
        }
    }
}
