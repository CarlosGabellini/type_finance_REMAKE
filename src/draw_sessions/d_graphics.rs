//The first screen of our graphic here for to show;

use ratatui::{
    Frame, 
    layout::{Alignment, Constraint, Layout, Rect}, 
    style::Style, 
    symbols::Marker, 
    text::{Line, Span}, 
    widgets::{Axis, Block, Borders, Chart, Dataset, GraphType, Paragraph}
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
    draw_the_chart(frame, chart_area, the_data);
    draw_categories(frame, _bottom_reserv, the_data);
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

fn draw_the_chart(frame: &mut Frame, area: Rect, the_graphic: &GraphicData) {
    let month_idx = (the_graphic.month.saturating_sub(1) as usize).min(11);

    let the_block = Block::default()
        .title(format!("Chart: Balance & Daily Expenses (01 to 31 of {} )",
            MONTHS_IN_YEAR[month_idx]))
        .borders(Borders::all())
        .border_type(ratatui::widgets::BorderType::Rounded)
        .border_style(Style::default().fg(super::CHARCOAL_BLUE));

    //Basicamente eh o retangulo principal do nosso grafico;
    let inner = the_block.inner(area);

    frame.render_widget(the_block, area);

    let [graph_area, summary_area] = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(1),
    ]).areas(inner);

    let datasets = vec![
        Dataset::default()
            .name("Balance")
            .marker(Marker::Braille)
            .graph_type(GraphType::Line)
            .style(Style::default().fg(super::VERDIGRIS))
            .data(&the_graphic.balance_series),
        
        Dataset::default()
            .name("Daily expenses")
            .marker(Marker::Braille)
            .graph_type(GraphType::Line)
            .style(Style::default().fg(super::BURNT_PEACH))
            .data(&the_graphic.expense_series),
    ];
    
        let x_labels = vec![
            Span::raw("01"),
            Span::raw("07"),
            Span::raw("13"),
            Span::raw("19"),
            Span::raw("25"),
            Span::raw("31"),
        ];
    
        let y_labels = vec![
            Span::raw("$0"),
            Span::raw(format!("${:.0}", the_graphic.max_y / 2.0)),
            Span::raw(format!("${:.0}", the_graphic.max_y)),
        ];
    
        let chart = Chart::new(datasets)
            .x_axis(
                Axis::default()
                    .style(Style::default().fg(super::CHARCOAL_BLUE))
                    .bounds([1.0, 31.0])
                    .labels(x_labels),
            )
            .y_axis(
                Axis::default()
                    .style(Style::default().fg(super::CHARCOAL_BLUE))
                    .bounds([0.0, the_graphic.max_y])
                    .labels(y_labels),
            );
    
        frame.render_widget(chart, graph_area);
    
        // Linha de resumo logo abaixo do gráfico
        let peak_in = match the_graphic.peak_income {
            Some((val, day)) => format!("+${:.2} ({:02}/{:02})", val, day, the_graphic.month),
            None => "-".to_string(),
        };
        let peak_out = match the_graphic.peak_expense {
            Some((val, day)) => format!("-${:.2} ({:02}/{:02})", val.abs(), day, the_graphic.month),
            None => "-".to_string(),
        };
    
        let summary = Paragraph::new(Line::from(vec![
            Span::raw(" • Peak Income: "),
            Span::styled(peak_in, Style::default().fg(super::VERDIGRIS)),
            Span::raw("  |  • Peak Expense: "),
            Span::styled(peak_out, Style::default().fg(super::BURNT_PEACH)),
            Span::raw("  |  • Daily Avg: "),
            Span::styled(
                format!("-${:.2}", the_graphic.daily_avg_expense.abs()),
                Style::default().fg(super::BURNT_PEACH),
            ),
        ]));
    
        frame.render_widget(summary, summary_area);
}

fn draw_categories(frame: &mut Frame, area: Rect, the_graphic: &GraphicData) {
    let block = Block::default()
        .title(" [ Expenses by Category & Monthly Summary ] ")
        .borders(Borders::ALL)
        .border_type(ratatui::widgets::BorderType::Rounded)
        .border_style(Style::default().fg(super::CHARCOAL_BLUE));

    let inner = block.inner(area);

    frame.render_widget(block, area);

    let [bars_area, summary_area] = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(1),
    ]).areas(inner);

    let bar_width = 30_usize;
    let mut lines: Vec<Line> = Vec::new();

    if the_graphic.categories.is_empty() {
        lines.push(Line::from(Span::styled(
            " No expenses recorded for this month.",
            Style::default().fg(super::CHARCOAL_BLUE),
        )));
    } else {
        // Mostra até 5 maiores categorias (ou mais se o terminal for alto)
        let max_rows = bars_area.height as usize;
        for (name, total, pct) in the_graphic.categories.iter().take(max_rows) {
            let filled = ((pct / 100.0) * bar_width as f64).round() as usize;
            let bar_filled = "●".repeat(filled.min(bar_width));
            let bar_empty = "○".repeat(bar_width.saturating_sub(filled));

            let label = format!(" @{:<13}", name);
            let stats = format!(" -${:.2} ({:5.1}%)", total.abs(), pct);
    
            lines.push(Line::from(vec![
                Span::styled(label, Style::default().fg(super::TUSCAN_SUN)),
                Span::raw("["),
                Span::styled(bar_filled, Style::default().fg(super::TUSCAN_SUN)),
                Span::styled(bar_empty, Style::default().fg(super::CHARCOAL_BLUE)),
                Span::raw("]"),
                Span::styled(stats, Style::default().fg(super::BURNT_PEACH)),
            ]));
        }
    }

    frame.render_widget(Paragraph::new(lines), bars_area);

    // Resumo geral do mês
    let income_word = if the_graphic.income_count == 1 {
        "tx"
    } else {
        "txs"
    };

    let expense_word = if the_graphic.expense_count == 1 {
        "tx"
    } else {
        "txs"
    };
    
    let bal_sign = if the_graphic.final_balance >= 0.0 { "+" } else { "-" };
    let bal_color = if the_graphic.final_balance >= 0.0 {
        super::VERDIGRIS
    } else {
        super::BURNT_PEACH
    };
    
    let summary = Line::from(vec![
        Span::raw(" Total Income: "),
        Span::styled(
            format!(
                "+${:.2} ({} {})",
                the_graphic.total_income, the_graphic.income_count, income_word
            ),
            Style::default().fg(super::VERDIGRIS),
        ),
        
        Span::raw("  |  Total Expenses: "),
        Span::styled(
            format!(
                "-${:.2} ({} {})",
                the_graphic.total_expense.abs(),
                the_graphic.expense_count,
                expense_word
            ),
            
            Style::default().fg(super::BURNT_PEACH),
        ),
        
        Span::raw("  |  Balance: "),
        Span::styled(
            format!("{}${:.2}", bal_sign, the_graphic.final_balance.abs()),
            Style::default().fg(bal_color),
        ),
    ]);

    frame.render_widget(Paragraph::new(summary), summary_area);
}