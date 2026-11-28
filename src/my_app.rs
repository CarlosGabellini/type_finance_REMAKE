//The beggin;

use ratatui::{
    Frame, crossterm::event::{self, Event, KeyCode}, widgets::{Block, Paragraph}
};

pub struct NewApp {
    pub should_quit: bool,
}

pub fn draw_the_terminal(frame: &mut Frame) {

    let hello_world = Paragraph::new(" Hello World!")
        .block(Block::bordered()
            .title(" type-finance ")
            .border_type(ratatui::widgets::BorderType::Rounded)
        );

    frame.render_widget(hello_world, frame.area());
}

pub fn events_on_terminal(new_app: &mut NewApp) -> std::io::Result<()> {
    if let Event::Key(key) = event::read()? {

        match key.code {
            KeyCode::Esc => new_app.should_quit = true,
            _ => {}
        }
    }
    
    Ok(())
}

impl NewApp {

    pub fn new() -> Self {
        Self { should_quit: false }
    }
}