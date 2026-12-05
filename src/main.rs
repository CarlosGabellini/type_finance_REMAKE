use ratatui::DefaultTerminal;

use crate::my_app::{NewApp, NewFilesSupport};

mod my_app;
mod events;
mod draw_terminal;
mod utils;

fn run_the_program(terminal: &mut DefaultTerminal, new_app: &mut NewApp) -> std::io::Result<()> {

    let mut new_files_supported = NewFilesSupport::new(0);
    
    while !new_app.should_quit {
        terminal.draw(|new_frame| draw_terminal::draw_main(new_frame, new_app))?;
        events::events_on_terminal(new_app)?;
    }

    Ok(())
}

fn main() -> std::io::Result<()> {
    
    let mut new_app_program = NewApp::new();
    let mut new_terminal = ratatui::init();

    let the_result = run_the_program(&mut new_terminal, &mut new_app_program);

    the_result
}
