use ratatui::DefaultTerminal;

use crate::{draw_sessions::draw_welc::draw_main, my_app::NewApp};

mod my_app;
mod events;
mod utils;
mod draw_sessions;

fn run_the_program(terminal: &mut DefaultTerminal, new_app: &mut NewApp) -> std::io::Result<()> {
    while !new_app.should_quit {
        terminal.draw(|new_frame| draw_main(new_frame, new_app))?;
        events::events_on_terminal(new_app)?;
    }

    Ok(())
}

fn main() -> std::io::Result<()> {
    
    let mut new_app_program = NewApp::new();

    let the_years = match utils::find_the_files() {
        Ok(see_years) => see_years,
        Err(error1) => return Err(std::io::Error::new(std::io::ErrorKind::Other, error1.to_string())),
    };

    new_app_program.see_years = the_years;          //Transferindo a posse do vetor;
    
    let mut new_terminal = ratatui::init();

    let the_result = run_the_program(&mut new_terminal, &mut new_app_program);
    ratatui::restore();

    the_result
}