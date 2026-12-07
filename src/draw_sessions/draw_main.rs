use ratatui::{Frame,
    layout::{Alignment, Constraint, Layout},
    widgets::{Block, Paragraph}
};

use crate::my_app::{NewApp};

//Cuidado! no draw as coisas vao ficar sendo calculadas 60 vezes por segundo, evite
// chamar funcoes de calculo aqui! se nao vai contra a otimizacao!

pub fn draw_new_main(frame: &mut Frame, my_new_app: &NewApp) {

    let [top, middle, below] = Layout::vertical([
        Constraint::Min(3),
        Constraint::Fill(9),
        Constraint::Fill(1),
    ]).areas(frame.area());


    //Outra forma de desempacotar um Option<()>
    let Some(the_main_year) = &my_new_app.the_main_year else { return };

    //Desempacotando o primeiro mes, na qual sempre comeca por ele;
    let Some(current_month) = the_main_year.wallet_of_months
        .get(0) else { return };


    //-------------------------------------------------------------------------------
    // A partir daqui nao fazemos mais operacoes, somente mostramos o que tem na tela.

    let [divide_top_left, divide_top_right] = Layout::horizontal([
        Constraint::Fill(1),
        Constraint::Fill(1),
    ]).areas(top);
    
    let top_of_main = Paragraph::new(
        format!("type_finance :: {}  /  {}", the_main_year.year, "January".to_string()))
    .alignment(Alignment::Left);

    let top_of_main_right = Paragraph::new(
        format!("wallet: {}", current_month.final_balance))  //Apenas leitura, como deve ser;
    .alignment(Alignment::Right);

    frame.render_widget(top_of_main, divide_top_left);
    frame.render_widget(top_of_main_right, divide_top_right);
}