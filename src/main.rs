use std::io;

use cargo_lens::{app::CargoLensApp, logging::logging::setup_tracing_logger};
use color_eyre::eyre::Result;
use crossterm::{
    event::{DisableMouseCapture, EnableMouseCapture},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};
use tracing::info;

/// RAII guard to ensure clean up and restoration of the terminal
/// even in cases of early, unexpected and panic outcomes
struct TerminalGuard;

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = crossterm::terminal::disable_raw_mode();
        let mut stdout = std::io::stdout();
        let _ = crossterm::execute!(
            stdout,
            crossterm::terminal::LeaveAlternateScreen,
            crossterm::event::DisableMouseCapture
        );
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    // setup logger/tracing, guard can not be dropped, it needs to life for the duration of the run
    // of this application
    let _guard = setup_tracing_logger();
    info!("Starting the CargoLens TUI application");

    color_eyre::install()?; // install error handler for pretty error reports
    enable_raw_mode()?; // in raw mode input is sent directly to the app (no line buffering, no echo)
    let _terminal_guard = TerminalGuard; // terminal guard to ensure terminal restoration

    // prepare the terminal and backend
    let mut stdout = io::stdout(); // get handler to STDOUT
    // switch terminal to alternate screen and enable mouse capture,
    // so UI won't overwrite the shell
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    // from STDOUT prepare the backend and also the terminal abstraction
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // create the instance of the app and run the event loop
    let res = CargoLensApp::new().run_app(&mut terminal);

    // return the terminal to the state before,
    // so it will keep running normally as before
    disable_raw_mode()?;
    // return back to the normal screen, disable mouse capture
    // show the cursor (it's disabled during the run of TUI app)
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;
    if let Err(err) = res {
        eprintln!("{:?}", err);
    }

    Ok(())
}
