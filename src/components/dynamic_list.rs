use ratatui::widgets::{Block, Borders, List, ListItem, Widget};

// implement our widget as a struct that will hold some inner state
// needed to fulfill business requirements
#[derive(Clone)]
pub struct DynamicList {
    items: Vec<String>,
    title: Option<String>,
}

// provide a specific implementation to control/modify the
// inner state of the widget
impl DynamicList {
    pub fn new(items: Vec<String>) -> Self {
        DynamicList { items, title: None }
    }

    pub fn set_items(&mut self, items: Vec<String>) {
        self.items = items;
    }

    pub fn set_title(&mut self, title: impl Into<String>) {
        self.title = Some(title.into());
    }
}

// implement the 'ratatui' trait Widget to gain the ability
// to easily integrate with the library
impl Widget for DynamicList {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        // internally represent the dynamic items as 'ListItem' data
        let items: Vec<ListItem> = self
            .items
            .iter()
            .map(|item| ListItem::new(item.clone()))
            .collect();
        // internally create the list widget
        let mut list = List::new(items);
        if let Some(title) = self.title {
            // and the optional wrapper block widget
            list = list.block(Block::default().borders(Borders::ALL).title(title));
        }
        // integrate with the 'ratatui' rendering function
        list.render(area, buf);
    }
}
