use std::ops::ControlFlow;

use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{
    style::{Color, Style},
    widgets::{Block, Borders, List, ListItem, ListState, StatefulWidget, Widget},
};
use tracing::debug;

use crate::{app::AppPage, components::common::EventHandler};

/// The `Menu` struct represents the main menu component in the TUI, allowing navigation between pages.
pub struct Menu {
    menu_items: Vec<AppPage>,
    selected: usize,
    current_page: AppPage,
}

impl Menu {
    /// Creates a new `Menu` with the given menu items.
    ///
    /// # Arguments
    /// * `menu_items` - A vector of `AppPage` items to display in the menu.
    pub fn new(menu_items: Vec<AppPage>) -> Self {
        let current_page = menu_items[0].clone();
        Self {
            menu_items,
            selected: 0,
            current_page,
        }
    }

    /// Resets the menu selection to the first item and sets the current page accordingly.
    pub fn reset(&mut self) {
        self.selected = 0;
        self.current_page = self.menu_items[0].clone();
    }
}

impl Widget for &Menu {
    /// Renders the menu as a selectable list in the TUI.
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        // create the list items from our dependencies (labeled dependencies, use the label for rendering)
        let list_items: Vec<ListItem> = self
            .menu_items
            .iter()
            .map(|menu_item| match menu_item {
                AppPage::MenuPage(label) => ListItem::new(label.clone()),
                AppPage::DependencyPage(label) => ListItem::new(label.clone()),
                AppPage::QuotePage(label) => ListItem::new(label.clone()),
            })
            .collect();

        // create the list state
        let mut state = ListState::default();
        state.select(Some(self.selected));

        // create the list widget ('ratatui')
        let list = List::new(list_items)
            .block(Block::default().title("Menu").borders(Borders::ALL))
            .highlight_symbol(">>")
            .highlight_style(Style::default().green().bg(Color::DarkGray));
        // render the list part of the dependency page
        StatefulWidget::render(&list, area, buf, &mut state);
    }
}

impl EventHandler<(), AppPage> for Menu {
    /// Returns a vector of event controls and their descriptions for menu navigation.
    fn get_event_controls(&self) -> Vec<(Event, String)> {
        let mut event_controls = Vec::new();
        event_controls.push((
            Event::Key(KeyEvent::new(KeyCode::Up, KeyModifiers::empty())),
            String::from("Move Up"),
        ));
        event_controls.push((
            Event::Key(KeyEvent::new(KeyCode::Down, KeyModifiers::empty())),
            String::from("Move Down"),
        ));
        event_controls.push((
            Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::empty())),
            String::from("Confirm the selected option"),
        ));
        event_controls
    }

    /// Handles keyboard events for menu navigation and selection.
    ///
    /// # Arguments
    /// * `event` - The input event to handle.
    ///
    /// # Returns
    /// * `ControlFlow` indicating whether to continue or break with the selected `AppPage`.
    fn handle_event(
        &mut self,
        event: crossterm::event::Event,
    ) -> color_eyre::eyre::Result<ControlFlow<(), AppPage>> {
        match event {
            Event::Key(key_event) => match key_event.code {
                KeyCode::Up => {
                    if self.selected > 0 {
                        self.selected -= 1;
                    }
                }
                KeyCode::Down => {
                    if self.selected + 1 < self.menu_items.len() {
                        self.selected += 1;
                    }
                }
                KeyCode::Enter => {
                    if !self.menu_items.is_empty() {
                        let selected_menu_item = &self.menu_items[self.selected];
                        debug!(
                            "Confirming the selected menu item: {:?}",
                            selected_menu_item
                        );
                        self.current_page = selected_menu_item.clone();
                    }
                }
                _ => {}
            },
            _ => {}
        }
        Ok(ControlFlow::Continue(self.current_page.clone()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
    use std::ops::ControlFlow;

    /// Tests that `Menu::new` sets the initial state correctly.
    #[test]
    fn test_menu_new_sets_initial_state() {
        let items = vec![
            AppPage::MenuPage("Menu".to_string()),
            AppPage::DependencyPage("Deps".to_string()),
        ];
        let menu = Menu::new(items.clone());
        assert_eq!(menu.selected, 0);
        assert_eq!(menu.current_page, items[0]);
        assert_eq!(menu.menu_items, items);
    }

    /// Tests that `Menu::reset` resets selection and current page.
    #[test]
    fn test_menu_reset_resets_selection_and_page() {
        let items = vec![
            AppPage::MenuPage("Menu".to_string()),
            AppPage::DependencyPage("Deps".to_string()),
        ];
        let mut menu = Menu::new(items.clone());
        menu.selected = 1;
        menu.current_page = items[1].clone();
        menu.reset();
        assert_eq!(menu.selected, 0);
        assert_eq!(menu.current_page, items[0]);
    }

    /// Tests that `get_event_controls` returns the expected controls.
    #[test]
    fn test_menu_get_event_controls() {
        let items = vec![AppPage::MenuPage("Menu".to_string())];
        let menu = Menu::new(items);
        let controls = menu.get_event_controls();
        assert!(controls.iter().any(|(_, desc)| desc == "Move Up"));
        assert!(controls.iter().any(|(_, desc)| desc == "Move Down"));
        assert!(
            controls
                .iter()
                .any(|(_, desc)| desc == "Confirm the selected option")
        );
    }

    /// Tests that moving up does not go below 0 and moving down does not go past the last item.
    #[test]
    fn test_menu_handle_event_up_down_bounds() {
        let items = vec![
            AppPage::MenuPage("A".to_string()),
            AppPage::MenuPage("B".to_string()),
        ];
        let mut menu = Menu::new(items.clone());
        // Move down
        let _ = menu.handle_event(Event::Key(KeyEvent::new(
            KeyCode::Down,
            KeyModifiers::empty(),
        )));
        assert_eq!(menu.selected, 1);
        // Move down again (should not go past end)
        let _ = menu.handle_event(Event::Key(KeyEvent::new(
            KeyCode::Down,
            KeyModifiers::empty(),
        )));
        assert_eq!(menu.selected, 1);
        // Move up
        let _ = menu.handle_event(Event::Key(KeyEvent::new(
            KeyCode::Up,
            KeyModifiers::empty(),
        )));
        assert_eq!(menu.selected, 0);
        // Move up again (should not go below 0)
        let _ = menu.handle_event(Event::Key(KeyEvent::new(
            KeyCode::Up,
            KeyModifiers::empty(),
        )));
        assert_eq!(menu.selected, 0);
    }

    /// Tests that pressing Enter sets the current page to the selected item.
    #[test]
    fn test_menu_handle_event_enter_sets_current_page() {
        let items = vec![
            AppPage::MenuPage("A".to_string()),
            AppPage::DependencyPage("B".to_string()),
        ];
        let mut menu = Menu::new(items.clone());
        // Move down to second item
        let _ = menu.handle_event(Event::Key(KeyEvent::new(
            KeyCode::Down,
            KeyModifiers::empty(),
        )));
        assert_eq!(menu.selected, 1);
        // Press Enter
        let _ = menu.handle_event(Event::Key(KeyEvent::new(
            KeyCode::Enter,
            KeyModifiers::empty(),
        )));
        assert_eq!(menu.current_page, items[1]);
    }

    /// Tests that handle_event returns ControlFlow::Continue with the current page.
    #[test]
    fn test_menu_handle_event_returns_control_flow_continue() {
        let items = vec![AppPage::MenuPage("A".to_string())];
        let mut menu = Menu::new(items.clone());
        let result = menu
            .handle_event(Event::Key(KeyEvent::new(
                KeyCode::Enter,
                KeyModifiers::empty(),
            )))
            .unwrap();
        match result {
            ControlFlow::Continue(page) => assert_eq!(page, items[0]),
            _ => panic!("Expected ControlFlow::Continue"),
        }
    }

    // Rendering tests for TUI widgets are usually done with integration or snapshot tests,
    // but you can at least check that the Widget trait is implemented and doesn't panic.
    /// Tests that rendering the `Menu` widget does not panic.
    #[test]
    fn test_menu_widget_trait_render_does_not_panic() {
        use ratatui::{layout::Rect, prelude::Buffer};
        let items = vec![AppPage::MenuPage("A".to_string())];
        let menu = Menu::new(items);
        let area = Rect::new(0, 0, 10, 2);
        let mut buf = Buffer::empty(area);
        menu.render(area, &mut buf);
    }
}
