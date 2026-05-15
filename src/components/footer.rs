use ratatui::{
    Frame,
    layout::Rect,
    widgets::{Block, Borders, Paragraph},
};

pub fn render(f: &mut Frame, area: Rect, message: &str) {
    // create a footer as Paragraph widget
    let footer = Paragraph::new(message).block(Block::default().borders(Borders::TOP));
    f.render_widget(footer, area);
}
