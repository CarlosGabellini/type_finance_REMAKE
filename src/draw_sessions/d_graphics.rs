//The first screen of our graphic here for to show;

use ratatui::{
    Frame, 
    layout::{Alignment, Constraint, Layout, Rect}, 
    style::Style, 
    text::{Line, Span}, 
    widgets::Paragraph
};

use crate::my_app::{GraphicData, MONTHS_IN_YEAR, NewApp};

///Drawing the first entry point for the graphic screen;
pub fn the_graphic_screen(frame: &mut Frame, the_app: &NewApp) {
    //Desempacotando o Option aqui, se tiver um mes ira fazer os
    // calculos necessarios;
    let Some(the_data) = &the_app.graphic1_data else { return };

    let start = the_app.see_years.len().saturating_sub(3);

    //Pegando o ano selecionado, a gente faz a mesma logica no draw_main;
    let year = the_app
        .year_state
        .selected()
        .and_then(|i| the_app.see_years.get(i + start))
        .copied()
        .unwrap_or(0);

    let [top_area, chart_area, _bottom_reserv] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Fill(1),
        Constraint::Length(10),     //Espaco reservado para as categorias;
    ]).areas(frame.area());

    draw_top(frame, top_area, year, the_data);
}

fn draw_top(frame: &mut Frame, area: Rect, year: i16, the_graphic: &GraphicData) {
    let month_idx = (the_graphic.month.saturating_sub(1) as usize).min(11);

    let [left, right] = Layout::horizontal([
        Constraint::Fill(1),
        Constraint::Length(26),
    ]).areas(area);

    let title = Paragraph::new(Line::from(vec![
        Span::styled("type-finance-remake", Style::default().fg(super::TUSCAN_SUN)),
        Span::raw(format!(" :: {} / {}", year, MONTHS_IN_YEAR[month_idx]))
    ])).alignment(Alignment::Center);

    let balance_color = if the_graphic.final_balance > 0.0 {
        super::VERDIGRIS
    } else {
        super::BURNT_PEACH
    };

    let sign = if the_graphic.final_balance >= 0.0 {
        "+"
    } else {
        "-"
    };

    let balance = Paragraph::new(Line::from(vec![
        Span::raw("sum_final: "),
        Span::styled(
            format!("{}${:.2}", sign, the_graphic.final_balance.abs()),
            Style::default().fg(balance_color),)
    ])).alignment(Alignment::Right);

    frame.render_widget(title, left);
    frame.render_widget(balance, right);
}