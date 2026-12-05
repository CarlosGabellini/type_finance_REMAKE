//Here is the main funcion of events;

use ratatui::crossterm::event::{self, Event, KeyCode};

use crate::my_app::NewApp;

pub fn events_on_terminal(new_app: &mut NewApp) -> std::io::Result<()> {
    if let Event::Key(key) = event::read()? {
        match key.code {
            KeyCode::Esc => new_app.should_quit = true,
            _ => {}
        }
    }

    Ok(())
}