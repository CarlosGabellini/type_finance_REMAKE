// Organizando as estruturas de desenho por arquivo;
// Isso vai ficar BEM mais facil de ler no futuro se cada arquivo
// cuidar de uma sessao da tela somente;

use ratatui::Frame;

use crate::my_app::{NewApp, Screen};

pub mod draw_welc;
pub mod draw_main;

/// Function responsible for navigating between the program's screens;
pub fn navegate_in_screens(framel: &mut Frame, my_new_app: &mut NewApp) {
    match my_new_app.screen {
        Screen::Main(_) => draw_main::draw_new_main(framel, my_new_app),
        Screen::WelcomeYear => draw_welc::draw_welcome(framel, my_new_app),
    }
}