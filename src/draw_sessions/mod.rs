// Organizando as estruturas de desenho por arquivo;
// Isso vai ficar BEM mais facil de ler no futuro se cada arquivo
// cuidar de uma sessao da tela somente;

use ratatui::{Frame, style::Color};

use crate::my_app::{NewApp, Screen};

pub mod draw_welc;
pub mod draw_main;
pub mod d_graphics;

/* ----------------------------------- Cores que vamos usar --------------------------------
       Meu aplicativo vai ter uma paleta de cores que vou prestar mais atencao, por que
   o estilo dele tambem eh importante para termos algo bom! Aqui esta as cores que vou
  usar para o projeto:

  Charcoal Blue => RGB (38, 70, 83)
  Verdigris => RGB (42, 157, 143)
  Tuscan Sun => RGB (233, 196, 106)
  Sandy Brown => RGB (244, 162, 97)
  Burnt Peach => RGB (231, 111, 81)

  link da paleta: https://coolors.co/palette/264653-2a9d8f-e9c46a-f4a261-e76f51
  -----------------------------------------------------------------------------------------
*/

//Colocando aqui no mod para carregar nos arquivos filhos depois, a nossa
// paleta de cores fica mais facil de visualizar e manter;
pub const CHARCOAL_BLUE: Color = Color::Rgb(38, 70, 83);
pub const VERDIGRIS: Color = Color::Rgb(42, 157, 143);
pub const TUSCAN_SUN: Color = Color::Rgb(233, 196, 106);
pub const SANDY_BROWN: Color = Color::Rgb(244, 162, 97);
pub const BURNT_PEACH: Color = Color::Rgb(231, 111, 81);

//Assim podemos carregar essa paleta de qualquer um dos filhos;

/// Function responsible for navigating between the program's screens;
pub fn navegate_in_screens(framel: &mut Frame, my_new_app: &mut NewApp) {
    match my_new_app.screen {
        Screen::Main(_) => draw_main::draw_new_main(framel, my_new_app),
        Screen::WelcomeYear => draw_welc::draw_welcome(framel, my_new_app),
        Screen::NewGraphic => d_graphics::the_graphic_screen(framel, my_new_app),
    }
}