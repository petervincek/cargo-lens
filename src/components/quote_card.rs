use ratatui::{
    layout::{Alignment, Constraint, Layout},
    text::Line,
    widgets::{Paragraph, Widget, Wrap},
};

/// QuoteCard represent data structure supporting the interactive (updatable) card
#[derive(Debug)]
pub struct QuoteCard {
    text: String,
    author: Option<String>,
}

impl QuoteCard {
    pub fn new(text: String, author: Option<String>) -> Self {
        QuoteCard { text, author }
    }

    // next few function will be responsible for modifying the inner state of this QuoteCard component/widget
    pub fn set_text(&mut self, text: String) {
        self.text = text;
    }

    pub fn set_author(&mut self, author: Option<String>) {
        self.author = author;
    }
}

// next implement the integration to ratatui library
impl Widget for QuoteCard {
    // implement the UI (visual part of the quite card)
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        // prepare the text to nicely fit the card
        let quote_text_parts = textwrap::wrap(&self.text, 40);
        let lines: Vec<Line> = quote_text_parts
            .iter()
            .map(|l| Line::from(l.as_ref()))
            .collect();
        let quote_text_lines_count: u16 = quote_text_parts.len().try_into().unwrap();

        // create a paragraph for the text and render it to right area
        let text_paragraph = Paragraph::new(lines).wrap(Wrap { trim: true });

        // in this branch render the author together with the quote
        if let Some(author) = self.author {
            let layout = Layout::vertical([
                Constraint::Length(quote_text_lines_count + 1),
                Constraint::Length(2),
            ]);
            let [text_area, author_area] = area.layout(&layout);

            // render it to the text_area
            text_paragraph.render(text_area, buf);

            // create a paragraph for the author and render it to the author_area
            let author_paragraph = Paragraph::new(author).alignment(Alignment::Right);
            author_paragraph.render(author_area, buf);
        } else {
            // in this branch render just the text without the author
            // render it to the provided area
            text_paragraph.render(area, buf);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::test_utils::buffer_to_string;

    use super::*;
    use ratatui::{layout::Rect, prelude::Buffer};

    #[test]
    fn test_quote_card_new_sets_fields() {
        let card = QuoteCard::new("Hello world".to_string(), Some("Author".to_string()));
        assert_eq!(card.text, "Hello world");
        assert_eq!(card.author, Some("Author".to_string()));

        let card2 = QuoteCard::new("No author".to_string(), None);
        assert_eq!(card2.text, "No author");
        assert_eq!(card2.author, None);
    }

    #[test]
    fn test_quote_card_set_text() {
        let mut card = QuoteCard::new("Old text".to_string(), Some("Author".to_string()));
        card.set_text("New text".to_string());
        assert_eq!(card.text, "New text");
    }

    #[test]
    fn test_quote_card_set_author() {
        let mut card = QuoteCard::new("Text".to_string(), Some("Old Author".to_string()));
        card.set_author(Some("New Author".to_string()));
        assert_eq!(card.author, Some("New Author".to_string()));
        card.set_author(None);
        assert_eq!(card.author, None);
    }

    #[test]
    fn test_quote_card_render_with_author_does_not_panic() {
        let card = QuoteCard::new("Quote text".to_string(), Some("Author".to_string()));
        let area = Rect::new(0, 0, 30, 7);
        let mut buf = Buffer::empty(area);
        card.render(area, &mut buf); // Should not panic
    }

    #[test]
    fn test_quote_card_render_without_author_does_not_panic() {
        let card = QuoteCard::new("Quote text".to_string(), None);
        let area = Rect::new(0, 0, 30, 7);
        let mut buf = Buffer::empty(area);
        card.render(area, &mut buf); // Should not panic
    }

    #[test]
    fn test_quote_card_visual_output_with_author() {
        let text = "Test Quote";
        let author = "Test Author";
        let card = QuoteCard::new(text.to_string(), Some(author.to_string()));
        let area = Rect::new(0, 0, 20, 7);
        let mut buf = Buffer::empty(area);
        card.render(area, &mut buf);

        let captured_text = buffer_to_string(&buf);
        assert!(
            captured_text.contains("Test Quote"),
            "Quote Card should contain the quote text"
        );
        assert!(
            captured_text.contains("Test Author"),
            "Quote Card should contain the quote author"
        );
    }

    #[test]
    fn test_quote_card_visual_output_without_author() {
        let text = "Test Quote";
        let card = QuoteCard::new(text.to_string(), None);
        let area = Rect::new(0, 0, 20, 7);
        let mut buf = Buffer::empty(area);
        card.render(area, &mut buf);

        let captured_text = buffer_to_string(&buf);
        assert!(
            captured_text.contains("Test Quote"),
            "Quote Card should contain the quote text"
        );
    }
}
