use color_eyre::eyre::{Result, eyre};
use crossterm::event::{self, Event, KeyCode};
use ratatui::{
    Terminal,
    backend::Backend,
    layout::{Constraint, Layout},
    widgets::{Block, Borders, List, ListItem},
};

use crate::{
    components::{dynamic_list, footer, header},
    dependency_tree,
};
pub struct CargoLensApp {}

impl CargoLensApp {
    pub fn new() -> Self {
        CargoLensApp {}
    }

    pub fn run_app<B: Backend>(&self, terminal: &mut Terminal<B>) -> Result<()> {
        let dynamic_list_1 = vec!["Alice", "Bob", "Charlie"];
        let dynamic_list_2 = vec!["Xenia", "Zachar"];
        let mut dynamic_list_widget = dynamic_list::DynamicList::new(
            dynamic_list_1.iter().map(|item| item.to_string()).collect(),
        );
        let mut loaded_set_1 = true;
        dynamic_list_widget.set_title("Dynamic".to_string());
        let mut dynamic_view_disabled = true;

        // main event/render loop
        loop {
            terminal
                .draw(|f| {
                    // closure with frame

                    // prepare the TUI layout for different widgets/components
                    let layout = Layout::vertical([
                        Constraint::Length(2),
                        Constraint::Fill(1),
                        Constraint::Length(3),
                    ]);
                    let [header_area, main_area, footer_area] = f.area().layout(&layout);
                    header::render(f, header_area, "Cargo Lens - Dependency Visualizer");
                    footer::render(f, footer_area, "Tips and Tricks");

                    let lock_file = dependency_tree::parse_lockfile("Cargo.lock")
                        .expect("Expecting to get the lockfile");
                    // println!("{:?}", &lock_file);
                    let dep_node = dependency_tree::build_dependency_tree(&lock_file, "cargo-lens");
                    if let Some(node) = dep_node
                        && dynamic_view_disabled
                    {
                        let lines = dependency_tree::dependency_tree_to_lines(&node, 0);
                        // println!("{:?}", &dep_node);
                        let list_items: Vec<ListItem> = lines
                            .iter()
                            .map(|line| ListItem::new(line.clone()))
                            .collect();
                        let list = List::new(list_items);
                        // using the frame render the list widget
                        f.render_widget(list, main_area);
                    } else if !dynamic_view_disabled {
                        f.render_widget(dynamic_list_widget.clone(), main_area);
                    } else {
                        // block widget
                        let block = Block::default().title("Cargo-Lens").borders(Borders::ALL);
                        // using the frame render the block widget
                        f.render_widget(block, main_area);
                    }
                })
                .map_err(|err| eyre!("{}", err))?;

            // pool for event every 100ms
            if event::poll(std::time::Duration::from_millis(100))? {
                if let Event::Key(key) = event::read()? {
                    if key.code == KeyCode::Char('q') {
                        break;
                    }
                    if key.code == KeyCode::Char('s') {
                        // switch
                        if loaded_set_1 {
                            dynamic_list_widget.set_items(
                                dynamic_list_2.iter().map(|item| item.to_string()).collect(),
                            );
                            loaded_set_1 = false;
                        } else {
                            dynamic_list_widget.set_items(
                                dynamic_list_1.iter().map(|item| item.to_string()).collect(),
                            );
                            loaded_set_1 = true;
                        }
                    }
                    if key.code == KeyCode::Char('t') {
                        // toggle
                        dynamic_view_disabled = !dynamic_view_disabled;
                    }
                }
            }
        }
        Ok(())
    }
}
