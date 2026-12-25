use std::vec;

use ratatui::{
    Frame, 
    layout::{Alignment, Constraint, Layout, Rect}, 
    style::{Color, Style}, 
    text::{Line, Span}, 
    widgets::{
        Block, 
        BorderType, 
        Borders, 
        Cell, 
        Paragraph, 
        Row, 
        Table, 
        TableState
    }
};

use crate::my_app::{
    FinancialTransation, 
    MONTHS_IN_YEAR, 
    MainState, 
    NewApp, 
    Screen, 
};

//Cuidado! no draw as coisas vao ficar sendo calculadas 60 vezes por segundo, evite
// chamar funcoes de calculo aqui! se nao vai contra a otimizacao!

//Definindo a paleta de cores abaixo em tempo de compilacao para colocar no codigo;
const CHARCOAL_BLUE: Color = Color::Rgb(38, 70, 83);
const VERDIGRIS: Color = Color::Rgb(42, 157, 143);
const TUSCAN_SUN: Color = Color::Rgb(233, 196, 106);
const SANDY_BROWN: Color = Color::Rgb(244, 162, 97);
const BURNT_PEACH: Color = Color::Rgb(231, 111, 81);

///Desenha a tela principal onde vai mostrar as nossas tabelas e a linha de comando
/// para comecarmos a fazer as nossas transacoes
pub fn draw_new_main(frame: &mut Frame, my_new_app: &mut NewApp) {

    let [top, middle, bellow] = Layout::vertical([
        Constraint::Length(1),         //Pequeno ajuste para o topo;
        Constraint::Fill(1),
        Constraint::Length(2),
    ]).areas(frame.area());


    let Some(current_month) = &my_new_app.current_month else { return; };

    //Pegar o ano selecionado na lista;
    let start = my_new_app.see_years.len().saturating_sub(3);
    
    let year = my_new_app
        .year_state
        .selected()
        .and_then(|i| my_new_app.see_years.get(i + start))
        .copied()
        .unwrap_or(0);

    let month_idx = (current_month.month.saturating_sub(1) as usize).min(11);

    //Alias para as nossas transacoes que serao desenhadas e dimensionadas;
    let my_transations = &current_month.financial_transations;
    
    //-------------------------------------------------------------------------------
    // A partir daqui nao fazemos mais operacoes, somente mostramos o que tem na tela.

    
    //Divide a tela em 2 para mostrar tanto o saldo final quanto mostrar o mes e o
    // ano selecionado
    let [divide_top_left, divide_top_right] = Layout::horizontal([
        Constraint::Fill(1),
        Constraint::Fill(1),
    ]).areas(top);
    
    let top_of_main = Paragraph::new(Line::from(vec![
        Span::styled("type-finance-REMAKE", Style::default().fg(TUSCAN_SUN)),
        Span::raw(format!(" :: {} / {}", year,  MONTHS_IN_YEAR[month_idx]))
    ])).alignment(Alignment::Center);

    let balance_color = if current_month.final_balance >= 0.0 { VERDIGRIS }
        else { BURNT_PEACH };

    let sign_balance = if current_month.final_balance >= 0.0 { "+" } else { "-" };

    let title_right = Paragraph::new(Line::from(vec![
        Span::raw("sum_final: "),
        Span::styled(
            format!("{}${:.2}", sign_balance, current_month.final_balance), 
            Style::default().fg(balance_color)),
    ])).alignment(Alignment::Right);


    frame.render_widget(top_of_main, divide_top_left);
    frame.render_widget(title_right, divide_top_right);
    
    //Funcao com assinatura grande, por enquanto vamos deixar assim;
    draw_the_middle(frame, middle, my_transations, 
        current_month.month, &mut my_new_app.table_state);

    
    draw_the_below(frame, my_new_app, bellow);
}

fn draw_the_middle(frame: &mut Frame, area: Rect, transations: &[FinancialTransation],
    month: u8, table_state: &mut TableState) {

    let new_outer_block = Block::default()
        .borders(Borders::all())
        .border_style(Style::default().fg(CHARCOAL_BLUE))
        .border_type(BorderType::Rounded);

    //Area principal da main;
    let inner_area = new_outer_block.inner(area);

    //Renderizando aqui;
    frame.render_widget(new_outer_block, area);

    let [table_area, shortcuts_area] = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(1),
    ]).areas(inner_area);

    //Desenhando as colunas a partir daqui, esse eh a principal visualizacao da nossa
    // tabela!
    let new_rows = transations.iter()
        .map(|f| {
            let is_positive = f.value >= 0.0;
            let value_color = if is_positive { VERDIGRIS }
                else { BURNT_PEACH };

            let sign_of_value = if is_positive { "+" } else { "-" };

            //Alinhamento visual do valor;
            let value_str = format!(" {}${:.2}", sign_of_value, f.value.abs());
            let date_str = format!(" {:02}/{:02} ", f.date, month);
            let desc_str = format!(" {}", f.description);
            let my_id = format!(" {:02}", f.id);

            let cat_str = if f.category.is_empty() {
                String::from(" - ")
            } else {
                format!(" @{} ", f.category)
            };

            Row::new(vec![
                Cell::from(my_id).style(Style::default().fg(SANDY_BROWN)),
                Cell::from("|").style(Style::default().fg(CHARCOAL_BLUE)),
                Cell::from(value_str).style(Style::default().fg(value_color)),
                Cell::from("|").style(Style::default().fg(CHARCOAL_BLUE)),
                Cell::from(date_str).style(Style::default().fg(SANDY_BROWN)),
                Cell::from("|").style(Style::default().fg(CHARCOAL_BLUE)),
                Cell::from(cat_str).style(Style::default().fg(TUSCAN_SUN)),
                Cell::from("|").style(Style::default().fg(CHARCOAL_BLUE)),
                Cell::from(desc_str),
            ])
        });

    let widths = [
        Constraint::Length(4),          //id das nossas transacoes;
        Constraint::Length(1),          //Separador;
        Constraint::Length(15),         //Aqui vai ser o valor do app;
        Constraint::Length(1),          //Separador;
        Constraint::Length(7),          //Data "25/11"
        Constraint::Length(1),          //Separador;
        Constraint::Length(16),         //Categoria do app aqui;
        Constraint::Length(1),          //Novo separador;
        Constraint::Fill(1),            //Descrição
    ];

    let shortcuts = Line::from(vec![
        Span::raw(" "),
        Span::styled("[I]", Style::default().fg(TUSCAN_SUN)),
        Span::raw(" Insert "),
        Span::styled("[m]", Style::default().fg(TUSCAN_SUN)),
        Span::raw(" Month "),
        Span::styled("[c]", Style::default().fg(TUSCAN_SUN)),
        Span::raw(" Categories "),
        Span::styled("[/]", Style::default().fg(TUSCAN_SUN)),
        Span::raw(" Filter "),
        Span::styled("[y]", Style::default().fg(TUSCAN_SUN)),
        Span::raw(" year "),
        Span::styled("[q]", Style::default().fg(TUSCAN_SUN)),
        Span::raw(" quit "),
    ]);

    let new_table_format = Table::new(new_rows, widths).column_spacing(0);
    
    frame.render_stateful_widget(new_table_format, table_area, table_state);
    frame.render_widget({Paragraph::new(shortcuts)}, shortcuts_area);
}

fn draw_the_below(frame: &mut Frame, my_app: &NewApp, area: Rect) {
    
    let new_line = match &my_app.screen {
        
        Screen::Main(MainState::Command { input, cursor }) => {
            // Converte o índice de caracteres para índice de byte (seguro para acentos/UTF-8)
            let byte_idx = input
                .char_indices()
                .nth(*cursor as usize)
                .map(|(i, _)| i)
                .unwrap_or(input.len());

            let before = &input[..byte_idx];
            let rest = &input[byte_idx..];

            let mut chars = rest.chars();
            let cursor_char = chars
                .next()
                .map(|c| c.to_string())
                .unwrap_or_else(|| " ".to_string());
            let after = chars.as_str();

            Line::from(vec![
                Span::styled(" > ", Style::default().fg(VERDIGRIS)),
                Span::raw(before),
                Span::styled(
                    cursor_char,
                    Style::default().bg(CHARCOAL_BLUE).fg(TUSCAN_SUN),
                ),
                Span::raw(after),
            ])
        }

        _ => Line::from(vec![
            Span::styled(" > ", Style::default().fg(TUSCAN_SUN)),
            Span::styled(
                " Press [i] or [:] to type a command!",
                Style::default().fg(VERDIGRIS),
            ),
        ]),
    };

    frame.render_widget(Paragraph::new(new_line), area);
}