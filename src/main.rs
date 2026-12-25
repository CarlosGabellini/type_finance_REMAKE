use ratatui::DefaultTerminal;

use crate::{draw_sessions::navegate_in_screens, my_app::NewApp};

use ratatui::crossterm::{
    event::{DisableMouseCapture, EnableMouseCapture},
    execute,
};

mod my_app;
mod events;
mod utils;
mod draw_sessions;
mod luacmd;

fn run_the_program(terminal: &mut DefaultTerminal, new_app: &mut NewApp) 
-> std::io::Result<()> {
    while !new_app.should_quit {
        terminal.draw(|new_frame| navegate_in_screens(new_frame, new_app))?;
        events::events_on_terminal(new_app)?;
    }

    Ok(())
}

fn main() -> std::io::Result<()> {

    //Agora embutimos a VM do lua dentro do NewApp, fica melhor para nao prescisar
    // invocar ela toda santa vez;
    let mut new_app_program = NewApp::new()
        .map_err(|err| 
            std::io::Error::new(std::io::ErrorKind::Other, err.to_string()))?;

    //Fazendo o calculo na main dos arquivos que ja temos antes de entrar
    // na struct, isso fica melhor do que calcular em qualquer outro lugar;
    let the_years = match utils::find_the_files() {
        Ok(see_years) => see_years,
        
        Err(error1) => return Err(std::io::Error::new
            (std::io::ErrorKind::Other, error1.to_string())),
    };

    //------------------------------------------------------------------------------
    //A partir daqui vamos comecar a inicializar o programa e usar tudo o que ele
    // tem a oferecer!
    
    new_app_program.see_years = the_years;          //Transferindo a posse do vetor;
    
    let mut new_terminal = ratatui::init();

    //Habilitando a captura do mouse para visualizar varias transacoes melhor;
    execute!(std::io::stdout(), EnableMouseCapture)?;

    let the_result = run_the_program(&mut new_terminal, &mut new_app_program);

    //Desabilitando aqui quando o programa acaba;
    execute!(std::io::stdout(), DisableMouseCapture)?;

    //Basicamente isso daqui eh para o terminal voltar ao normal em qualquer
    // circunstancia;
    ratatui::restore();

    the_result
}