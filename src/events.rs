//Here is the main funcion of events;

use ratatui::crossterm::event::{self, Event, KeyCode};

use crate::my_app::{InputMode, NewApp, Screen};

pub fn events_on_terminal(new_app: &mut NewApp) -> std::io::Result<()> {

    if let Event::Key(key) = event::read()? {
        match (new_app.screen, key.code) {
            (Screen::WelcomeYear, KeyCode::Esc) => new_app.should_quit = true,
            
            (Screen::WelcomeYear, KeyCode::Up) => {
                if new_app.new_welcome.input_mode == InputMode::Normal {
                    new_app.year_state.select_next();
                }
            }
            
            (Screen::WelcomeYear, KeyCode::Down) => {
                if new_app.new_welcome.input_mode == InputMode::Normal {
                    new_app.year_state.select_previous();
                }
            }

            (Screen::WelcomeYear, KeyCode::Char(':')) => {
                match new_app.new_welcome.input_mode {
                    InputMode::Normal => new_app.new_welcome.input_mode = InputMode::Command,
                    InputMode::Command => new_app.new_welcome.input_mode = InputMode::Normal,
                }
            },

            (Screen::WelcomeYear, KeyCode::Char(c)) => {
                if new_app.new_welcome.input_mode == InputMode::Command {
                    new_app.new_welcome.command_input.push(c);
                }
            }

            (Screen::WelcomeYear, KeyCode::Backspace) => {
                if new_app.new_welcome.input_mode == InputMode::Command {
                    new_app.new_welcome.command_input.pop();
                }
            }
            
            _ => {}
        }
    }

    Ok(())
}