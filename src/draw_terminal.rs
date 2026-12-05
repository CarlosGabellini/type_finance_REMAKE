use ratatui::{Frame, widgets::{Block, Paragraph}};

use crate::my_app::{NewApp, NewFilesSupport, Screen};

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

pub fn draw_main(frame: &mut Frame, my_new_app: &mut NewApp) {
    if my_new_app.screen == Screen::WelcomeYear {
        let hello_world = Paragraph::new(" Hello World!")
            .block(Block::bordered().border_type(ratatui::widgets::BorderType::Rounded));

        frame.render_widget(hello_world, frame.area());
    }
}