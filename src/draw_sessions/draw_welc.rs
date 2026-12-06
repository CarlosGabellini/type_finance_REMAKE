use ratatui::{
    Frame, 
    layout::{Alignment, Constraint, Layout, Rect}, 
    style::Color, 
    widgets::{Block, List, ListItem, Paragraph}};

use crate::{draw_sessions::draw_main::draw_new_main, my_app::{InputMode, NewApp, Screen}};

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

//Onde vai ficar e carregar o nosso baner para a gente usar ele depois;
const BANNER: &str = include_str!("../../assets/type_finance.txt");

pub fn draw_welcome(frame: &mut Frame, my_new_app: &mut NewApp) {
    //Dividindo a tela;
    let [_, banner_area, years_area, _, cmd_area] = Layout::vertical([
        Constraint::Fill(1),        //Empurra o conteúdo para o centro vertical
        Constraint::Length(8),     // Altura exata do BANNER
        Constraint::Length(5),      // Altura para os 3 últimos anos + borda/espaço
        Constraint::Fill(1),
        Constraint::Length(3)
    ]).areas(frame.area());

    let my_border_color = Color::Rgb(42, 157, 143);

    let full_banner = Paragraph::new(BANNER)
        .alignment(Alignment::Center)
        .style(my_border_color);

    frame.render_widget(full_banner, banner_area);
    render_year(frame, my_new_app, years_area);

    //Prescisamos dessa condicao para que o app somente renderize a primeira tela;
    if my_new_app.screen == Screen::WelcomeYear {
        render_bar_command(frame, my_new_app, cmd_area);
    }
}

pub fn render_year(frame: &mut Frame, app: &mut NewApp, area: Rect) {

    let [_, center_area, _] = Layout::horizontal([
        Constraint::Fill(1),
        Constraint::Length(20),
        Constraint::Fill(1),
    ]).areas(area);


    let start = app.see_years.len().saturating_sub(3);
    let recent_years = &app.see_years[start..];
    
    let itens: Vec<ListItem> = recent_years
        .iter()
        .map(|year| ListItem::new(format!("  {}  ", year)))
        .collect();

    let list = List::new(itens)
        .block(Block::bordered().title("Select Year!"))
        .highlight_symbol(">> ");

    frame.render_stateful_widget(list, center_area, &mut app.year_state);
}

pub fn render_bar_command(frame: &mut Frame, app: &NewApp, area: Rect) {
    let (text, border_color) = match app.new_welcome.input_mode {
        InputMode::Normal => (
            "Press ':' and type 'cr <year>' to create or see other year | Enter to select".
                to_string(),
            Color::Rgb(38, 70, 83),
        ),

        InputMode::Command => (
            format!(":{}", app.new_welcome.command_input),
            Color::Rgb(233, 196, 106),
        ),
    };

    let command_box = Paragraph::new(text)
        .block(Block::bordered().border_style(border_color));

    frame.render_widget(command_box, area);
}