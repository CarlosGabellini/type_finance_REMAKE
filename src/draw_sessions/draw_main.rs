use ratatui::{Frame, widgets::{Block, Paragraph}};

use crate::my_app::NewApp;

pub fn draw_new_main(frame: &mut Frame, my_new_app: &mut NewApp) {

    let happy_2027 = match &my_new_app.the_main_year {
        Some(the_main_year) => the_main_year.year,
        None => 14,
    };

    let screen_main = Paragraph::new(format!("Happy {}", happy_2027))
        .block(Block::bordered().title("The main!"));

    frame.render_widget(screen_main, frame.area());
}