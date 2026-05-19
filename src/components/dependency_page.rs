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
    components::common::EventHandler,
    dependency_tree::{self, LabeledDependencyNode, dependency_tree_to_labeled_nodes},
    service::crates::{CrateFetchedData, Crates},
};

/// The `DependencyPage` struct represents the TUI page for displaying and interacting with
/// the dependency tree and crate details. It manages the list of dependencies, selection state,
/// and the currently loaded crate detail.
#[derive(Debug)]
pub struct DependencyPage {
    crates_service: Arc<Crates>,
    dependencies: Vec<LabeledDependencyNode>,
    selected: usize,
    crate_detail: Option<CrateFetchedData>,
}

impl DependencyPage {
    /// Creates a new `DependencyPage` by parsing the lockfile and building the dependency tree.
    ///
    /// # Arguments
    /// * `crates_service` - Shared reference to the Crates service for async API calls.
    pub fn new(crates_service: Arc<Crates>) -> Self {
        let lock_file =
            dependency_tree::parse_lockfile("Cargo.lock").expect("Expecting to get the lockfile");
        let maybe_dep_node = dependency_tree::build_dependency_tree(&lock_file, "cargo-lens");
        if let Some(dep_node) = maybe_dep_node {
            let dependencies = dependency_tree_to_labeled_nodes(&dep_node, 0);
            Self {
                crates_service,
                dependencies: dependencies,
                selected: 0,
                crate_detail: None,
            }
        } else {
            Self {
                crates_service,
                dependencies: vec![],
                selected: 0,
                crate_detail: None,
            }
        }
    }

    /// Sets the crate detail data to be displayed in the detail pane.
    ///
    /// # Arguments
    /// * `crate_fetched_data` - The fetched crate data to display.
    pub fn set_crate_data(&mut self, crate_fetched_data: CrateFetchedData) {
        self.crate_detail = Some(crate_fetched_data);
    }
}

impl Widget for &DependencyPage {
    /// Renders the dependency list and detail pane for the dependency page.
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        // prepare the layout
        let layout = Layout::horizontal([Constraint::Fill(3), Constraint::Fill(6)]);
        let [list_area, detail_area] = area.layout(&layout);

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
        event_controls
    }
    /// Handles keyboard events for navigation and selection in the dependency page.
    fn handle_event(&mut self, event: Event) -> Result<ControlFlow<(), ()>> {
        match event {
            Event::Key(key_event) => match key_event.code {
                KeyCode::Esc => {
                    // return from the widget/page
                    // so do not return anything, just signal that we are done with this page
                    return Ok(ControlFlow::Break(()));
                }
                KeyCode::Up => {
                    if self.selected > 0 {
                        self.selected -= 1;
                    }
                }
                KeyCode::Down => {
                    if self.selected + 1 < self.dependencies.len() {
                        self.selected += 1;
                    }
                }
                KeyCode::Enter => {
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
                _ => {}
            },
            _ => {}
        }
        Ok(ControlFlow::Continue(()))
    }
}
