use std::{
    collections::HashMap,
    ops::ControlFlow,
    sync::{Arc, Mutex},
};

use color_eyre::eyre::{Result, eyre};
use crossterm::event::{self, Event, KeyCode, KeyEvent};
use ratatui::{
    Frame, Terminal,
    backend::Backend,
    layout::{Constraint, Layout},
};
use tracing::{debug, error};

use crate::{
    components::{
        common::EventHandler, dependency_page::DependencyPage, footer::Footer, header::Header,
        menu::Menu, quote_page::QuotePage,
    },
    service::{
        crates::{CrateFetchedData, Crates, CratesError},
        event_bus::EventBus,
        quote::{Quote, QuoteData, QuoteError},
    },
    utils::format::create_navigation_message,
};

/// `AppEvent` enum represents all the application events/messages
/// used for async communication between the main terminal/rendering loop
/// and any async task that is offloaded to another thread -> I/O task, network calls etc.
#[derive(Debug)]
pub enum AppEvent {
    CrateFetched(Result<CrateFetchedData, CratesError>),
    QuoteFetched(Result<QuoteData, QuoteError>),
}

/// `AppPage` enum represents all the application state (pages)
/// that can be rendered and are supported, idea is to use this as
/// a way to navigate between different TUI pages and features
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AppPage {
    MenuPage(String),
    DependencyPage(String),
    QuotePage(String),
}

/// `CargoLensApp` is the structure that represents the entry point for
/// this application, it creates all the services, pages, wires all the dependencies
/// and run the main loop with rendering and event handling, manages navigation for the app
pub struct CargoLensApp {
    layout: Layout,
    header: Header,
    footer: Footer,
    menu_page: Menu,
    dependency_page: Arc<Mutex<DependencyPage>>,
    quote_page: Arc<Mutex<QuotePage>>,
    event_bus: EventBus<AppEvent>,
    current_page: AppPage,
    footer_messages: HashMap<AppPage, String>,
}

/// `Quit` is just simple enum used for signalling the total quit of the application
#[derive(Debug, PartialEq, Eq)]
enum Quit {
    Yes,
    No,
}

impl CargoLensApp {
    /// crates the main application instance
    /// with pages, event bus, services, registers event handlers and wires dependencies
    pub fn new() -> Self {
        // create the Menu page
        let menu_app_page = AppPage::MenuPage(String::from("Menu"));
        let dependency_app_page = AppPage::DependencyPage(String::from("Dependency Page"));
        let quote_app_page = AppPage::QuotePage(String::from("Quote of The Day Page"));
        let menu_page = Menu::new(vec![
            menu_app_page.clone(),
            dependency_app_page.clone(),
            quote_app_page.clone(),
        ]);

        // prepare the async communication channels (to exchange data from async operations between threads)
        // create the event bus
        let event_bus: EventBus<AppEvent> = EventBus::new();
        let (tx, register_handler) = event_bus.create_channel();

        // inject the tx (Sender) to the crates service for async communication feature through channels
        let crates_service = Arc::new(Crates::new(tx));
        // create another dependency for CargoLensApp
        let dependency_page = Arc::new(Mutex::new(
            DependencyPage::new(crates_service.clone(), ".").unwrap(),
        ));
        // register the handler for the receiver part of the async communication
        register_handler(Box::new({
            let dependency_page = Arc::clone(&dependency_page);
            move |app_event| {
                match app_event {
                    AppEvent::CrateFetched(result) => {
                        match result {
                            Ok(crate_data) => {
                                debug!("Received crate data: {:?}", crate_data);
                                // Optionally update shared state here
                                let mut page = dependency_page.lock().unwrap();
                                page.set_crate_data(crate_data);
                            }
                            Err(err) => {
                                error!("Error fetching crate data: {:?}", err);
                            }
                        }
                    }
                    _ => {}
                }
                Ok(())
            }
        }));

        // create another event/message specific channel for async communication
        let (tx, register_handler) = event_bus.create_channel();
        let quote_service = Arc::new(Quote::new(tx));
        let quote_page = Arc::new(Mutex::new(QuotePage::new(quote_service)));
        register_handler(Box::new({
            let quote_page = Arc::clone(&quote_page);
            move |app_event| {
                match app_event {
                    AppEvent::QuoteFetched(result) => match result {
                        Ok(quote_data) => {
                            debug!("Received quote data: {:?}", quote_data);
                            let mut page = quote_page.lock().unwrap();
                            page.update_quote_data(quote_data);
                        }
                        Err(err) => {
                            error!("Error fetching quote data: {:?}", err);
                        }
                    },
                    _ => {}
                }
                Ok(())
            }
        }));

        let footer_message_quote_page =
            create_navigation_message(quote_page.lock().unwrap().get_event_controls());
        let footer_message_dep_page =
            create_navigation_message(dependency_page.lock().unwrap().get_event_controls());
        let footer_message_menu_page = create_navigation_message(menu_page.get_event_controls());
        let mut footer_messages: HashMap<AppPage, String> = HashMap::new();
        footer_messages.insert(quote_app_page, footer_message_quote_page);
        footer_messages.insert(dependency_app_page, footer_message_dep_page);
        footer_messages.insert(menu_app_page.clone(), footer_message_menu_page);

        // prepare the TUI layout for different widgets/components
        let layout = Layout::vertical([
            Constraint::Length(2),
            Constraint::Fill(1),
            Constraint::Length(3),
        ]);
        CargoLensApp {
            layout: layout,
            header: Header::new(String::from("Cargo Lens - Dependency Visualizer")),
            footer: Footer::new(String::from("Navigation controls placeholder")),
            menu_page: menu_page,
            dependency_page: dependency_page,
            quote_page: quote_page,
            event_bus: event_bus,
            current_page: menu_app_page,
            footer_messages: footer_messages,
        }
    }

    /// runs the main application loop responsible for rendering widgets/components,
    /// handling user's events from the terminal like key and mouse events and
    /// handling application wide events from async services and method calls
    pub fn run_app<B: Backend>(&mut self, terminal: &mut Terminal<B>) -> Result<()> {
        // main event/render loop
        loop {
            // 1. render the TUI widgets/components
            terminal
                .draw(|f| {
                    // closure with frame
                    self.render_widgets(f);
                })
                .map_err(|err| eyre!("{}", err))?;

            // 2. handle the terminal input events like key and mouse events
            if Quit::Yes == self.handle_term_events()? {
                break;
            }
            // 3. handle the application wide events coming from async services and method/function calls
            self.event_bus.try_process();
        }
        Ok(())
    }

    /// rendering widgets function based on the selected/current page (according to navigation)
    fn render_widgets(&mut self, f: &mut Frame<'_>) {
        // prepare the layout
        let [header_area, main_area, footer_area] = f.area().layout(&self.layout);
        f.render_widget(&self.header, header_area);

        // set the right footer message
        self.footer.set_message(String::from(
            self.footer_messages.get(&self.current_page).unwrap(),
        ));
        // this logic here is base for navigation between different parts of application pages - TUI
        match self.current_page {
            AppPage::MenuPage(_) => {
                f.render_widget(&self.menu_page, main_area);
                f.render_widget(&self.footer, footer_area);
            }
            AppPage::DependencyPage(_) => {
                let page = self.dependency_page.lock().unwrap();
                f.render_widget(&*page, main_area);
                f.render_widget(&self.footer, footer_area);
            }
            AppPage::QuotePage(_) => {
                let page = self.quote_page.lock().unwrap();
                f.render_widget(&*page, main_area);
                f.render_widget(&self.footer, footer_area);
            }
        }
    }

    /// terminal input events handler for all the key and mouse events coming from terminal interaction
    fn handle_term_events(&mut self) -> Result<Quit> {
        // pool for event every 100ms
        if event::poll(std::time::Duration::from_millis(100))? {
            let current_event = event::read()?;
            if let Event::Key(key) = current_event {
                // handle the key event according to the currently set page - part of navigation
                match self.current_page {
                    AppPage::MenuPage(_) => return self.handle_menu_page(current_event, key),
                    AppPage::DependencyPage(_) => {
                        return self.handle_dependency_page(current_event, key);
                    }
                    AppPage::QuotePage(_) => {
                        return self.handle_quote_page(current_event, key);
                    }
                }
            }
        }
        Ok(Quit::No)
    }

    /// terminal event handler for page `AppPage::MenuPage`
    fn handle_menu_page(&mut self, current_event: Event, key: KeyEvent) -> Result<Quit> {
        if key.code == KeyCode::Char('q') {
            return Ok(Quit::Yes);
        }
        // delegate any other key event to the selected widget itself
        if let ControlFlow::Continue(selected_page) = self.menu_page.handle_event(current_event)?
            && self.current_page != selected_page
        {
            self.current_page = selected_page;
        }
        Ok(Quit::No)
    }

    /// terminal event handler for page `AppPage::DependencyPage`
    fn handle_dependency_page(&mut self, current_event: Event, key: KeyEvent) -> Result<Quit> {
        if key.code == KeyCode::Char('q') {
            return Ok(Quit::Yes);
        }
        let mut page = self.dependency_page.lock().unwrap();
        if let ControlFlow::Break(_) = page.handle_event(current_event)? {
            // if we receive break, that means we are done with this page, reset the menu page
            // and go back to the menu
            self.menu_page.reset();
            self.current_page = AppPage::MenuPage(String::from("Menu"));
        }
        Ok(Quit::No)
    }

    /// terminal event handler for page `AppPage::QuotePage`
    fn handle_quote_page(&mut self, current_event: Event, key: KeyEvent) -> Result<Quit> {
        if key.code == KeyCode::Char('q') {
            return Ok(Quit::Yes);
        }
        let mut page = self.quote_page.lock().unwrap();
        if let ControlFlow::Break(_) = page.handle_event(current_event)? {
            // if we receive break, that means we are done with this page, reset the menu page
            // and go back to the menu
            self.menu_page.reset();
            self.current_page = AppPage::MenuPage(String::from("Menu"));
        }
        Ok(Quit::No)
    }
}
