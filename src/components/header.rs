use ratatui::{
    Frame,
    layout::Rect,
    style::Style,
    widgets::{Block, Borders, Paragraph},
};

pub fn render(f: &mut Frame, area: Rect, title: &str) {
    // create the header as a Paragraph widget
    let header = Paragraph::new(title)
        .style(Style::new().red().bold())
        .block(Block::default().borders(Borders::BOTTOM));
    // render that header using the frame and the specific are that should the widget be rendered on
    f.render_widget(header, area);
}
