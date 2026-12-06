//Here is the main funcion of events;

use ratatui::crossterm::event::{self, Event, KeyCode};

use crate::my_app::{InputMode, NewApp, Screen};

pub fn events_on_terminal(new_app: &mut NewApp) -> std::io::Result<()> {

    if let Event::Key(key) = event::read()? {
        match (new_app.screen, key.code) {
            (Screen::WelcomeYear, KeyCode::Esc) => new_app.should_quit = true,
            (Screen::Main, KeyCode::Esc) => new_app.should_quit = true,
            
            (Screen::WelcomeYear, KeyCode::Up) => {
                if new_app.new_welcome.input_mode == InputMode::Normal {
                    new_app.year_state.select_previous();
                }
            }
            
            (Screen::WelcomeYear, KeyCode::Down) => {
                if new_app.new_welcome.input_mode == InputMode::Normal {
                    new_app.year_state.select_next();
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

            (Screen::WelcomeYear, KeyCode::Enter) => {

                if new_app.new_welcome.input_mode == InputMode::Command {
                    let parts: Vec<&str> = new_app.new_welcome.command_input.trim()
                        .split_whitespace()
                        .collect();

                    if parts.len() == 2 && parts[0] == "cr" {
                        if let Ok(put_year) = parts[1].parse::<i16>() {
                            //Cria o arquivo da struct NewFile support;
                            // Salvar no disco como utils::save_the_file;
                            // Abre direto na tela do Screen::Main;

                            match new_app.set_the_main_year(put_year) {
                                Ok(_) => new_app.screen = Screen::Main,
                                Err(erro2) => return Err(std::io::Error::new(
                                    std::io::ErrorKind::Other, erro2.to_string())),
                            }
                            
                            new_app.screen = Screen::Main;
                        }
                    }
                }

                if new_app.new_welcome.input_mode == InputMode::Normal {

                    if let Some(index) = new_app.year_state.selected() {
                        let start = new_app.see_years.len().saturating_sub(3);
                        
                        if let Some(&year) = new_app.see_years.get(index + start) {
                            match new_app.set_the_main_year(year) {
                                Ok(_) => new_app.screen = Screen::Main,
                                Err(erro2) => return Err(std::io::Error::new(
                                    std::io::ErrorKind::Other, erro2.to_string())),
                            }
                        }
                    }
                }
            }
            
            _ => {}
        }
    }

    Ok(())
}