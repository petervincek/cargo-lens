use std::ops::ControlFlow;

use color_eyre::eyre::Result;
use crossterm::event::Event;

/// `EventHandler<B, C = ()>` trait to cover common functionality
/// supported by our custom interactive components/widgets
pub trait EventHandler<B, C = ()> {
    fn handle_event(&mut self, event: Event) -> Result<ControlFlow<B, C>>;
    fn get_event_controls(&self) -> Vec<(Event, String)>;
}
