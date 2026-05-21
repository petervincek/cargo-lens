use std::{ops::ControlFlow, sync::Arc};

use color_eyre::eyre::Result;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{
    layout::{Constraint, Direction, Layout},
    widgets::Widget,
};

use crate::{
    components::{common::EventHandler, quote_card::QuoteCard},
    service::quote::{Quote, QuoteData},
};

#[derive(Debug)]
pub struct QuotePage {
    quote_service: Arc<Quote>,
    quote_data: QuoteData,
}

impl QuotePage {
    pub fn new(quote_service: Arc<Quote>) -> Self {
        Self {
            quote_service,
            quote_data: QuoteData {
                text: String::from("quote placeholder"),
                author: Some(String::from("author placeholder")),
            },
        }
    }

    pub fn update_quote_data(&mut self, quote_data: QuoteData) {
        self.quote_data = quote_data;
    }
}

impl Widget for &QuotePage {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        // Define the desired width and height for the card
        let card_width = 50;
        let card_height = 10;

        // Create vertical layout: top margin, card, bottom margin
        let vertical = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length((area.height.saturating_sub(card_height)) / 2),
                Constraint::Length(card_height),
                Constraint::Min(0),
            ])
            .split(area);

        // Create horizontal layout: left margin, card, right margin
        let horizontal = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Length((area.width.saturating_sub(card_width)) / 2),
                Constraint::Length(card_width),
                Constraint::Min(0),
            ])
            .split(vertical[1]);

        let card_area = horizontal[1];

        QuoteCard::new(self.quote_data.text.clone(), self.quote_data.author.clone())
            .render(card_area, buf);
    }
}

impl EventHandler<(), ()> for QuotePage {
    fn get_event_controls(&self) -> Vec<(Event, String)> {
        let mut event_controls = Vec::new();
        event_controls.push((
            Event::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::empty())),
            String::from("Exit the page"),
        ));
        event_controls.push((
            Event::Key(KeyEvent::new(KeyCode::Char('r'), KeyModifiers::CONTROL)),
            String::from("Refresh quote"),
        ));
        event_controls
    }

    fn handle_event(&mut self, event: crossterm::event::Event) -> Result<ControlFlow<(), ()>> {
        match event {
            // match just key events
            Event::Key(key_event) => {
                match (key_event.code, key_event.modifiers) {
                    (KeyCode::Esc, _) => {
                        // return from the widget/page
                        // so do not return anything, just signal that we are done with this page
                        return Ok(ControlFlow::Break(()));
                    }
                    (KeyCode::Char('r'), KeyModifiers::CONTROL) => {
                        // refresh the quote
                        self.quote_service.fetch_quote();
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        Ok(ControlFlow::Continue(()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::service::quote::{Quote, QuoteData};
    use crate::test_utils::buffer_to_string;
    use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
    use ratatui::{layout::Rect, prelude::Buffer};
    use std::sync::Arc;

    #[test]
    fn test_quote_page_new_sets_fields() {
        let quote_service = Arc::new(Quote::new(tokio::sync::mpsc::channel(1).0));
        let page = QuotePage::new(quote_service);
        assert_eq!(page.quote_data.text, "quote placeholder");
        assert_eq!(
            page.quote_data.author,
            Some("author placeholder".to_string())
        );
    }

    #[test]
    fn test_quote_page_update_quote_data() {
        let quote_service = Arc::new(Quote::new(tokio::sync::mpsc::channel(1).0));
        let mut page = QuotePage::new(quote_service);
        let new_data = QuoteData {
            text: "new quote".to_string(),
            author: Some("new author".to_string()),
        };
        page.update_quote_data(new_data.clone());
        assert_eq!(page.quote_data.text, "new quote");
        assert_eq!(page.quote_data.author, Some("new author".to_string()));
    }

    #[test]
    fn test_quote_page_render_does_not_panic() {
        let quote_service = Arc::new(Quote::new(tokio::sync::mpsc::channel(1).0));
        let page = QuotePage::new(quote_service);
        let area = Rect::new(0, 0, 80, 24);
        let mut buf = Buffer::empty(area);
        (&page).render(area, &mut buf); // Should not panic
    }

    #[test]
    fn test_get_event_controls_contains_expected_events() {
        let quote_service = Arc::new(Quote::new(tokio::sync::mpsc::channel(1).0));
        let page = QuotePage::new(quote_service);
        let controls = page.get_event_controls();
        assert!(controls.iter().any(|(event, desc)| matches!(event, Event::Key(KeyEvent { code: KeyCode::Esc, .. }) if desc.contains("Exit"))));
        assert!(controls.iter().any(|(event, desc)| matches!(event, Event::Key(KeyEvent { code: KeyCode::Char('r'), modifiers: KeyModifiers::CONTROL, .. }) if desc.contains("Refresh"))));
    }

    #[test]
    fn test_handle_event_esc_returns_break() {
        let quote_service = Arc::new(Quote::new(tokio::sync::mpsc::channel(1).0));
        let mut page = QuotePage::new(quote_service);
        let result = page
            .handle_event(Event::Key(KeyEvent::new(
                KeyCode::Esc,
                KeyModifiers::empty(),
            )))
            .unwrap();
        match result {
            ControlFlow::Break(()) => {}
            _ => panic!("Expected ControlFlow::Break"),
        }
    }

    #[tokio::test]
    async fn test_handle_event_refresh_quote_calls_service() {
        // We can't easily intercept fetch_quote without a mock, but we can at least check that it doesn't panic
        let quote_service = Arc::new(Quote::new(tokio::sync::mpsc::channel(1).0));
        let mut page = QuotePage::new(quote_service);
        let result = page.handle_event(Event::Key(KeyEvent::new(
            KeyCode::Char('r'),
            KeyModifiers::CONTROL,
        )));
        assert!(result.is_ok());
        // No panic, returns Continue
        assert!(matches!(result.unwrap(), ControlFlow::Continue(())));
    }

    #[test]
    fn test_handle_event_other_key_returns_continue() {
        let quote_service = Arc::new(Quote::new(tokio::sync::mpsc::channel(1).0));
        let mut page = QuotePage::new(quote_service);
        let result = page.handle_event(Event::Key(KeyEvent::new(
            KeyCode::Char('x'),
            KeyModifiers::empty(),
        )));
        assert!(result.is_ok());
        assert!(matches!(result.unwrap(), ControlFlow::Continue(())));
    }

    #[test]
    fn test_quote_card_dynamic_sizing_short_quote() {
        let quote_service = Arc::new(Quote::new(tokio::sync::mpsc::channel(1).0));
        let mut page = QuotePage::new(quote_service);
        page.update_quote_data(QuoteData {
            text: "Short quote.".to_string(),
            author: Some("Author".to_string()),
        });
        let area = Rect::new(0, 0, 80, 24);
        let mut buf = Buffer::empty(area);
        (&page).render(area, &mut buf);
        // The card should be centered and not exceed the quote length + borders
        // Check that the quote appears in the buffer
        assert!(
            buffer_to_string(&buf).contains("Short quote"),
            "Short quote should appear in the buffer"
        );
    }

    #[test]
    fn test_quote_card_dynamic_sizing_long_quote_wraps() {
        let quote_service = Arc::new(Quote::new(tokio::sync::mpsc::channel(1).0));
        let mut page = QuotePage::new(quote_service);
        let long_quote = "This is a very long quote that should be wrapped across multiple lines to fit inside the dynamically sized quote card widget. The card should expand in height to fit all lines of the quote without truncation.";
        page.update_quote_data(QuoteData {
            text: long_quote.to_string(),
            author: Some("Long Author Name".to_string()),
        });
        let area = Rect::new(0, 0, 50, 20); // Small width to force wrapping
        let mut buf = Buffer::empty(area);
        (&page).render(area, &mut buf);
        // The card should be centered and the quote should be wrapped
        // Check that the first word and last word appear in the buffer

        assert!(
            buffer_to_string(&buf).contains("This"),
            "First word of long quote should appear in the buffer"
        );
        println!("result: {}", buffer_to_string(&buf));
        assert!(
            buffer_to_string(&buf).contains("truncation"),
            "Last word of long quote should appear in the buffer"
        );
    }
}
