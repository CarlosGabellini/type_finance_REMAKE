//Here is the main funcion of events;

use ratatui::crossterm::event::{self, Event, KeyCode};

use crate::my_app::{NewApp, Screen};

pub fn events_on_terminal(new_app: &mut NewApp) -> std::io::Result<()> {

    if let Event::Key(key) = event::read()? {
        match (new_app.screen, key.code) {
            (Screen::WelcomeYear, KeyCode::Esc) => new_app.should_quit = true,
            (Screen::WelcomeYear, KeyCode::Up) => new_app.year_state.select_previous(),
            (Screen::WelcomeYear, KeyCode::Down) => new_app.year_state.select_last(),

            
            _ => {}
        }
    }

    Ok(())
}