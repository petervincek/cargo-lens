use std::{ops::ControlFlow, sync::Arc, vec};

use color_eyre::eyre::Result;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{
    layout::{Constraint, Layout},
    style::{Color, Style},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph, StatefulWidget, Widget},
};
use tracing::debug;

use crate::{
    components::{common::EventHandler, input::TextInput},
    dependency_tree::{
        self, LabeledDependencyNode, dependency_tree_to_labeled_nodes,
        parse_root_package_name_from_toml,
    },
    service::crates::{CrateFetchedData, Crates},
};

#[derive(Debug)]
enum DependencyPageState {
    Browse,
    Search,
}

/// The `DependencyPage` struct represents the TUI page for displaying and interacting with
/// the dependency tree and crate details. It manages the list of dependencies, selection state,
/// and the currently loaded crate detail.
#[derive(Debug)]
pub struct DependencyPage {
    crates_service: Arc<Crates>,
    all_project_dependencies: Vec<LabeledDependencyNode>,
    dependencies: Vec<LabeledDependencyNode>,
    selected: usize,
    crate_detail: Option<CrateFetchedData>,
    page_state: DependencyPageState,
    search_text_input_widget: TextInput,
    search_text: Option<String>,
}

impl DependencyPage {
    /// Creates a new `DependencyPage` by parsing the lockfile and building the dependency tree.
    ///
    /// # Arguments
    /// * `crates_service` - Shared reference to the Crates service for async API calls.
    pub fn new(crates_service: Arc<Crates>, project_path: &str) -> anyhow::Result<Self> {
        let lock_file = dependency_tree::parse_lockfile(project_path)?;
        let root_name = parse_root_package_name_from_toml(project_path)?;
        let maybe_dep_node = dependency_tree::build_dependency_tree(&lock_file, &root_name);
        if let Some(dep_node) = maybe_dep_node {
            let dependencies = dependency_tree_to_labeled_nodes(&dep_node, 0);
            Ok(Self {
                crates_service,
                all_project_dependencies: dependencies.clone(),
                dependencies: dependencies,
                selected: 0,
                crate_detail: None,
                page_state: DependencyPageState::Browse,
                search_text_input_widget: TextInput::new(String::from("Search")),
                search_text: None,
            })
        } else {
            Ok(Self {
                crates_service,
                all_project_dependencies: vec![],
                dependencies: vec![],
                selected: 0,
                crate_detail: None,
                page_state: DependencyPageState::Browse,
                search_text_input_widget: TextInput::new(String::from("Search")),
                search_text: None,
            })
        }
    }

    /// Sets the crate detail data to be displayed in the detail pane.
    ///
    /// # Arguments
    /// * `crate_fetched_data` - The fetched crate data to display.
    pub fn set_crate_data(&mut self, crate_fetched_data: CrateFetchedData) {
        self.crate_detail = Some(crate_fetched_data);
    }

    fn set_page_state(&mut self, page_state: DependencyPageState) {
        self.page_state = page_state;
    }
}

impl Widget for &DependencyPage {
    /// Renders the dependency list and detail pane for the dependency page.
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        // based on the page_state (Search,Browse) render the search input widget
        // and prepare the layout
        let (list_area, detail_area) = match self.page_state {
            DependencyPageState::Search => {
                // prepare the layout
                let vertical_layout =
                    Layout::vertical([Constraint::Length(3), Constraint::Fill(1)]);
                let first_row_layout = Layout::horizontal([Constraint::Fill(1)]);
                let second_row_layout =
                    Layout::horizontal([Constraint::Fill(3), Constraint::Fill(6)]);

                let [first_row_area, second_row_area] = area.layout(&vertical_layout);
                let [search_area] = first_row_area.layout(&first_row_layout);
                let [list_area, detail_area] = second_row_area.layout(&second_row_layout);

                self.search_text_input_widget.render(search_area, buf);
                (list_area, detail_area)
            }
            DependencyPageState::Browse => {
                // prepare the layout
                let layout = Layout::horizontal([Constraint::Fill(3), Constraint::Fill(6)]);
                let [list_area, detail_area] = area.layout(&layout);
                (list_area, detail_area)
            }
        };

        // create the list items from our dependencies (labeled dependencies, use the label for rendering)
        let list_items: Vec<ListItem> = self
            .dependencies
            .iter()
            .map(|labeled_node| ListItem::new(labeled_node.label.clone()))
            .collect();

        // create the list state
        let mut state = ListState::default();
        state.select(Some(self.selected));

        // create the list widget ('ratatui')
        let list = List::new(list_items)
            .block(Block::default().title("Dependencies").borders(Borders::ALL))
            .highlight_symbol(">>")
            .highlight_style(Style::default().green().bg(Color::DarkGray));
        // render the list part of the dependency page
        StatefulWidget::render(&list, list_area, buf, &mut state);

        // prepare the detail page
        if self.dependencies.is_empty() {
            let detail_paragraph = Paragraph::new("No dependencies found.")
                .block(Block::default().title("Details").borders(Borders::ALL));
            detail_paragraph.render(detail_area, buf);
            return;
        }

        if let Some(fetched_data) = &self.crate_detail {
            let krate = &fetched_data.crate_response.krate;
            let keywords = if krate.keywords.is_empty() {
                "none".to_string()
            } else {
                krate.keywords.join(", ")
            };
            let description = krate
                .description
                .as_deref()
                .unwrap_or("No description provided.");
            let homepage = krate.homepage.as_deref().unwrap_or("No homepage URL.");
            let repository = krate.repository.as_deref().unwrap_or("No repository URL.");
            let documentation = krate
                .documentation
                .as_deref()
                .unwrap_or("No documentation URL.");

            let detail_text = format!(
                "\n{name}\n\
        {desc}\n\n\
        {stable}\n\
        {keywords}\n\n\
        {homepage}\n\
        {repo}\n\
        {docs}",
                name = format!("Name: {}", krate.name),
                desc = format!("Description: {}", description),
                stable = format!("Current Stable Version: {}", krate.max_stable_version),
                keywords = format!("Keywords: {}", keywords),
                homepage = format!("Homepage: {}", homepage),
                repo = format!("Repository: {}", repository),
                docs = format!("Documentation: {}", documentation),
            );

            let detail_paragraph = Paragraph::new(detail_text)
                .block(
                    Block::default()
                        .title(format!(
                            "dependency: {}, project's version: {}",
                            fetched_data.requested_dep_name, fetched_data.requested_dep_version
                        ))
                        .borders(Borders::ALL)
                        .border_style(Style::default().fg(Color::Cyan)),
                )
                .style(Style::default().fg(Color::White).bg(Color::Black));

            // render the detail part of the UI
            detail_paragraph.render(detail_area, buf);
        }
    }
}

impl EventHandler<(), ()> for DependencyPage {
    /// Returns a vector of (Event, description) tuples for navigation/help display.
    fn get_event_controls(&self) -> Vec<(Event, String)> {
        let mut event_controls = Vec::new();
        event_controls.push((
            Event::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::empty())),
            String::from("Exit the page"),
        ));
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
            String::from("Confirm the selection of dependency"),
        ));
        event_controls.push((
            Event::Key(KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL)),
            String::from("Toggle search"),
        ));
        event_controls
    }
    /// Handles keyboard events for navigation and selection in the dependency page.
    fn handle_event(&mut self, event: Event) -> Result<ControlFlow<(), ()>> {
        match event {
            // match just key events
            Event::Key(key_event) => {
                match (key_event.code, key_event.modifiers, &self.page_state) {
                    (KeyCode::Esc, _, _) => {
                        // return from the widget/page
                        // so do not return anything, just signal that we are done with this page
                        return Ok(ControlFlow::Break(()));
                    }
                    (KeyCode::Up, _, DependencyPageState::Browse) => {
                        if self.selected > 0 {
                            self.selected -= 1;
                        }
                    }
                    (KeyCode::Down, _, DependencyPageState::Browse) => {
                        if self.selected + 1 < self.dependencies.len() {
                            self.selected += 1;
                        }
                    }
                    (KeyCode::Enter, _, DependencyPageState::Browse) => {
                        if !self.dependencies.is_empty() {
                            // Show detail view for self.dependencies[self.selected]
                            let selected_dependency = &self.dependencies[self.selected];
                            debug!(
                                "Confirming the selected dependency: {}",
                                selected_dependency.label.trim()
                            );
                            let _join_handle = self.crates_service.fetch_dependency(
                                &selected_dependency.dependency_node.name,
                                &selected_dependency.dependency_node.version,
                            );
                        }
                    }
                    (KeyCode::Char('s'), KeyModifiers::CONTROL, _) => {
                        // toggle search
                        self.set_page_state(match self.page_state {
                            DependencyPageState::Browse => DependencyPageState::Search,
                            DependencyPageState::Search => DependencyPageState::Browse,
                        });
                    }
                    (_, _, DependencyPageState::Search) => {
                        // propagate/delegate any other event to the search text input widget
                        if let ControlFlow::Break(Some(text_input)) =
                            self.search_text_input_widget.handle_event(event)?
                        {
                            debug!(
                                "text_input: '{:?}' provided from the seach text input widget",
                                text_input
                            );
                            // reset the selection, there will be probably some filtering done based on the provided text_input
                            // selected index can be invalid
                            self.selected = 0;
                            if text_input.is_empty() {
                                self.search_text = None;
                                self.dependencies = self.all_project_dependencies.clone();
                            } else {
                                self.search_text = Some(text_input.clone());
                                let filtered_dependencies: Vec<LabeledDependencyNode> = self
                                    .all_project_dependencies
                                    .iter()
                                    .filter(|labeled_node| {
                                        labeled_node.label.clone().contains(&text_input)
                                    })
                                    .map(|labeled_node| labeled_node.clone())
                                    .collect();
                                self.dependencies = filtered_dependencies;
                            }
                            // switch back to the Browse state
                            self.page_state = DependencyPageState::Browse;
                        }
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
    use crate::service::crates::{
        CrateFetchedData, CrateInfo, CrateResponse, CrateVersionMetadata,
    };
    use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
    use ratatui::{layout::Rect, prelude::Buffer};
    use std::ops::ControlFlow;
    use std::sync::Arc;

    fn dummy_crates() -> Arc<Crates> {
        Arc::new(Crates::with_base_url(
            tokio::sync::mpsc::channel(1).0,
            "http://localhost".to_string(),
        ))
    }

    #[test]
    fn test_dependency_page_new_initializes_state() {
        let page = DependencyPage::new(dummy_crates(), ".").unwrap();
        assert_eq!(page.selected, 0);
        assert!(matches!(page.page_state, DependencyPageState::Browse));
        assert_eq!(page.search_text_input_widget.get_buffer(), "Search");
    }

    #[test]
    fn test_set_crate_data_sets_detail() {
        let mut page = DependencyPage::new(dummy_crates(), ".").unwrap();
        let crate_info = CrateInfo {
            id: "foo".to_string(),
            name: "foo".to_string(),
            keywords: vec!["bar".to_string()],
            categories: vec!["baz".to_string()],
            max_stable_version: "1.0.0".to_string(),
            description: Some("desc".to_string()),
            homepage: Some("https://homepage".to_string()),
            documentation: Some("https://docs".to_string()),
            repository: Some("https://repo".to_string()),
        };
        let crate_response = CrateResponse {
            krate: crate_info,
            versions: vec![CrateVersionMetadata {
                id: 1,
                num: "1.0.0".to_string(),
            }],
        };
        let data = CrateFetchedData::new(crate_response, "foo".to_string(), "1.0.0".to_string());
        page.set_crate_data(data.clone());
        assert!(page.crate_detail.is_some());
        assert_eq!(
            page.crate_detail.as_ref().unwrap().requested_dep_name,
            "foo"
        );
    }

    #[test]
    fn test_set_page_state() {
        let mut page = DependencyPage::new(dummy_crates(), ".").unwrap();
        page.set_page_state(DependencyPageState::Search);
        assert!(matches!(page.page_state, DependencyPageState::Search));
        page.set_page_state(DependencyPageState::Browse);
        assert!(matches!(page.page_state, DependencyPageState::Browse));
    }

    #[test]
    fn test_render_does_not_panic() {
        let page = DependencyPage::new(dummy_crates(), ".").unwrap();
        let area = Rect::new(0, 0, 80, 24);
        let mut buf = Buffer::empty(area);
        (&page).render(area, &mut buf);
    }

    #[test]
    fn test_handle_event_toggle_search() {
        let mut page = DependencyPage::new(dummy_crates(), ".").unwrap();
        assert!(matches!(page.page_state, DependencyPageState::Browse));
        let _ = page.handle_event(Event::Key(KeyEvent::new(
            KeyCode::Char('s'),
            KeyModifiers::CONTROL,
        )));
        assert!(matches!(page.page_state, DependencyPageState::Search));
        let _ = page.handle_event(Event::Key(KeyEvent::new(
            KeyCode::Char('s'),
            KeyModifiers::CONTROL,
        )));
        assert!(matches!(page.page_state, DependencyPageState::Browse));
    }

    #[test]
    fn test_handle_event_up_down_selection() {
        let mut page = DependencyPage::new(dummy_crates(), ".").unwrap();
        // Add dummy dependencies for navigation
        page.dependencies = vec![
            LabeledDependencyNode {
                label: "A".to_string(),
                dependency_node: crate::dependency_tree::DependencyNode {
                    name: "a".to_string(),
                    version: "1.0.0".to_string(),
                    children: vec![],
                },
            },
            LabeledDependencyNode {
                label: "B".to_string(),
                dependency_node: crate::dependency_tree::DependencyNode {
                    name: "b".to_string(),
                    version: "1.0.0".to_string(),
                    children: vec![],
                },
            },
        ];
        page.selected = 1;
        let _ = page.handle_event(Event::Key(KeyEvent::new(
            KeyCode::Up,
            KeyModifiers::empty(),
        )));
        assert_eq!(page.selected, 0);
        let _ = page.handle_event(Event::Key(KeyEvent::new(
            KeyCode::Down,
            KeyModifiers::empty(),
        )));
        assert_eq!(page.selected, 1);
    }

    #[test]
    fn test_handle_event_esc_returns_break() {
        let mut page = DependencyPage::new(dummy_crates(), ".").unwrap();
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
}
