use std::io;

use color_eyre::eyre::{Result, eyre};
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{
    Terminal,
    backend::{Backend, CrosstermBackend},
    widgets::{Block, Borders},
};

fn main() -> Result<()> {
    color_eyre::install()?; // install error handler for pretty error reports
    enable_raw_mode()?; // in raw mode input is sent directly to the app (no line buffering, no echo)

    // prepare the terminal and backend
    let mut stdout = io::stdout(); // get handler to STDOUT
    // switch terminal to alternate screen and enable mouse capture,
    // so UI won't overwrite the shell
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    // from STDOUT prepare the backend and also the terminal abstraction
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // call the ratatui loop logic, the main application loop,
    // pass the terminal abstraction
    let res = run_app(&mut terminal);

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

fn run_app<B: Backend>(terminal: &mut Terminal<B>) -> Result<()> {
    // main event/render loop
    loop {
        terminal
            .draw(|f| {
                // closure with frame
                let size = f.area(); // full terminal size
                // block widget
                let block = Block::default().title("Cargo-Lens").borders(Borders::ALL);
                // using the frame render the block widget
                f.render_widget(block, size);
            })
            .map_err(|err| eyre!("{}", err))?;

        // pool for event every 100ms
        if event::poll(std::time::Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                if key.code == KeyCode::Char('q') {
                    break;
                }
            }
        }
    }
    Ok(())
}
