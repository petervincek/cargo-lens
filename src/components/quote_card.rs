use ratatui::{
    layout::{Alignment, Constraint, Layout},
    widgets::{Block, Borders, Paragraph, Widget},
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
        // create a paragraph for the text and render it to right area
        let text_paragraph = Paragraph::new(self.text)
            .block(Block::new().borders(Borders::ALL))
            .alignment(Alignment::Center);

        // in this branch render the author together with the quote
        if let Some(author) = self.author {
            let layout = Layout::vertical([Constraint::Length(5), Constraint::Length(2)]);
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

        // The text should be centered in the first 5 rows, inside a border
        // The author should be right-aligned in the last 2 rows
        // Check that the corners have border symbols
        assert_eq!(buf[(0, 0)].symbol(), "┌");
        assert_eq!(buf[(19, 0)].symbol(), "┐");
        assert_eq!(buf[(0, 4)].symbol(), "└");
        assert_eq!(buf[(19, 4)].symbol(), "┘");
        // The author should appear in the last two rows, right-aligned
        let author_row = 5; // first row of author area
        let author_start = 20 - author.len();
        for (i, ch) in author.chars().enumerate() {
            assert_eq!(
                buf[(author_start as u16 + i as u16, author_row)].symbol(),
                &ch.to_string()
            );
        }
    }

    #[test]
    fn test_quote_card_visual_output_without_author() {
        let text = "Test Quote";
        let card = QuoteCard::new(text.to_string(), None);
        let area = Rect::new(0, 0, 20, 7);
        let mut buf = Buffer::empty(area);
        card.render(area, &mut buf);

        // The text should be centered in the area, inside a border
        assert_eq!(buf[(0, 0)].symbol(), "┌");
        assert_eq!(buf[(19, 0)].symbol(), "┐");
        assert_eq!(buf[(0, 6)].symbol(), "└");
        assert_eq!(buf[(19, 6)].symbol(), "┘");
        // The text should appear somewhere in the buffer
        let mut found = false;
        for y in 0..7 {
            for x in 0..20 {
                if buf[(x, y)].symbol() == "T" {
                    found = true;
                }
            }
        }
        assert!(found, "Text should appear in the buffer");
    }
}
