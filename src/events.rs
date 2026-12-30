//Here is the main funcion of events;

use ratatui::crossterm::event::{
    self, 
    Event::{self}, 
    KeyCode, 
    KeyModifiers, 
    MouseEventKind
};

use crate::{luacmd::ParseCommand, my_app::{
    GraphicData, 
    InputMode, 
    MainState::{self, Normal}, 
    NewApp, 
    Screen
}};

pub fn events_on_terminal(new_app: &mut NewApp) -> std::io::Result<()> {
    match event::read()? {
        Event::Key(new_key) => {

            //Para qualquer lugar do app que quisermos fazer isso sai do aplicativo;
            if new_key.code == KeyCode::Char('q')
                && new_key.modifiers.contains(KeyModifiers::CONTROL) {
                new_app.should_quit = true;
                return Ok(());
            }

            match new_app.screen {
                //Quando iniciamos o app, caimos diretamente na tela do WelcomeYear;
                Screen::WelcomeYear => welcome_year_events(new_app, new_key.code)?,
                Screen::Main(_) => events_on_the_main(new_app, new_key.code)?,
                Screen::NewGraphic => the_events_graphic1(new_app, new_key.code)?,
            }
        }

        Event::Mouse(mouse) => {
            if matches!(new_app.screen, Screen::Main(_)) {
                let total = new_app
                    .current_month
                    .as_ref()
                    .map(|m| m.financial_transations.len())
                    .unwrap_or(0);

                match mouse.kind {
                    MouseEventKind::ScrollDown => {
                        let offset = new_app.table_state.offset();
                        if offset + 1 < total {
                            *new_app.table_state.offset_mut() = offset + 1;
                        }
                    }
                    
                    MouseEventKind::ScrollUp => {
                        let offset = new_app.table_state.offset();
                        *new_app.table_state.offset_mut() = offset.saturating_sub(1);
                    }
                    
                    _ => {}
                }
            }
        }

        _ => {}
    }

    Ok(())
}

/// The function signature must include the KeyCode so that it can subsequently be passed
/// to the other function;
pub fn welcome_year_events(new_app: &mut NewApp, key: KeyCode) -> std::io::Result<()> {

    match new_app.new_welcome.input_mode {
        InputMode::Normal => match key {
            KeyCode::Up => new_app.year_state.select_previous(),
            KeyCode::Down => new_app.year_state.select_next(),

            KeyCode::Char(':') => new_app.new_welcome.input_mode = InputMode::Command,
            KeyCode::Enter => extract_the_year(new_app)?,
            _ => {},
        }

        InputMode::Command => match key {
            KeyCode::Char(':') => new_app.new_welcome.input_mode = InputMode::Normal,

            //Adicionando a tecla esc aqui para mais uma alternativa;
            KeyCode::Esc => new_app.new_welcome.input_mode = InputMode::Normal,

            //Nao me pergunte por que sem as chaves isso daqui nao funciona;
            KeyCode::Backspace => { new_app.new_welcome.command_input.pop(); },
            KeyCode::Char(c) => new_app.new_welcome.command_input.push(c),
            KeyCode::Enter => execute_command_for_year(new_app)?,
            _ => {},
        }
    }

    Ok(())
}

pub fn extract_the_year(my_new_app: &mut NewApp) -> std::io::Result<()> {
    let Some(index) = my_new_app.year_state.selected() else { return Ok(()); };
    let start = my_new_app.see_years.len().saturating_sub(3);

    //Condicao importante para nao ocorrer o bug de abrir o ano errado pelo indice;
    if let Some(&year) = my_new_app.see_years.get(index + start) {
        my_new_app.open_the_year(year)
            .map_err(|err| std::io::Error::new(
                std::io::ErrorKind::Other, err.to_string()))?;

        my_new_app.screen = Screen::Main(Normal);
    }

    Ok(())
}

pub fn execute_command_for_year(my_new_app: &mut NewApp) -> std::io::Result<()> {
    let parts: Vec<&str> = my_new_app
        .new_welcome
        .command_input
        .trim()
        .split_whitespace()
        .collect();

    if parts.len() == 2 && parts[0] == "cr" {
        if let Ok(put_year) = parts[1].parse::<i16>() {

            //Basicamente ele carrega o mes na memoria ram, e se nao tiver
            // ele cria, alem de salvar o mes;

            //Atualizando o comando cr para criar os meses corretamente, e nao 
            // prescisar chamar o primeiro diretamente.
            my_new_app.open_the_year(put_year)
                .map_err(|err| 
                    std::io::Error::new(std::io::ErrorKind::Other, err.to_string()))?;
            
            //Se voltar para a tela principal, os anos estarao organizados;
            if !my_new_app.see_years.contains(&put_year) {
                my_new_app.see_years.push(put_year);
                my_new_app.see_years.sort();
            }

            //Apontar para o ano que acabamos de criar;
            let start = my_new_app.see_years.len().saturating_sub(3);
            if let Some(pos) = my_new_app.see_years.iter()
                .position(|&y| y == put_year) {
                    let visible_idx = pos.saturating_sub(start);
                    my_new_app.year_state.select(Some(visible_idx));
                }

            my_new_app.new_welcome.input_mode = InputMode::Normal;
            my_new_app.screen = Screen::Main(Normal);
        }
    }

    Ok(())
}

fn events_on_the_main(my_new_app: &mut NewApp, chave_code: KeyCode) -> std::io::Result<()> {

    let Screen::Main(state) = &mut my_new_app.screen else { return Ok(()); };

    match state {
        MainState::Normal => match chave_code {
            //Ambos conseguem abrir a linha de comando;
            KeyCode::Char(':') | KeyCode::Char('i') => {
                *state = MainState::Command {
                    input: String::new(),
                    cursor: 0,
                }
            }

            //Colocando a opcao de voltar ao menu;
            KeyCode::Esc => { my_new_app.screen = Screen::WelcomeYear; },
    
            _ => {}
        }

        MainState::Command { input, cursor } => match chave_code {
            KeyCode::Esc => {
                *state = MainState::Normal;
            }

            KeyCode::Left => {
                *cursor = cursor.saturating_sub(1);
            }

            KeyCode::Right => {
                let len = input.chars().count() as u32;
                if *cursor < len {
                    *cursor += 1;
                }
            }

            KeyCode::Backspace => {
                if *cursor > 0 {
                    if let Some((byte_idx, _)) = input
                        .char_indices().nth(*cursor as usize - 1) {

                        //Se apagar no backspace, a funcao registrara aqui!
                        input.remove(byte_idx);
                        *cursor -= 1 as u32;
                    }
                }
            }

            KeyCode::Char(c) => {
                let byte_idx = input
                    .char_indices()
                    .nth(*cursor as usize)
                    .map(|(i, _)| i)
                    .unwrap_or(input.len());

                input.insert(byte_idx, c);
                *cursor += 1;
            }

            KeyCode::Enter => {
                let cmd_text_area = input.clone();
                input.clear();
                *cursor = 0 as u32;
                
                enter_command_lua(my_new_app, &cmd_text_area)?;
            }

            _ => {}
        }
    }

    Ok(())
}

fn enter_command_lua(my_new_app: &mut NewApp, input: &str) -> std::io::Result<()> {
    
    match my_new_app.lua_parser.parse(input) {
        ParseCommand::Add { value, category, date, description,} => {
            if let Some(month) = &mut my_new_app.current_month {
                //Coracao da logica para entrar uma nova transacao;
                month.add_new_transation(value, date);
                month.add_descrition(description);

                if let Some(last) = month.financial_transations.last_mut() {
                    last.category = category;
                }

                month.sort_by_date();
            }
        },

        ParseCommand::Save => {
            let start = my_new_app.see_years.len().saturating_sub(3);

            if let Some(&idx_year) = my_new_app
                .year_state
                .selected()
                .and_then(|n| my_new_app.see_years.get(start + n)) {
                    my_new_app.save_current_month(idx_year)
                        .map_err(|error| std::io::Error::new(
                            std::io::ErrorKind::Other, error.to_string()))?;
                }
        },
        
        ParseCommand::Err(_msg) => {},
        ParseCommand::Open(target_month) => {
            let start = my_new_app.see_years.len().saturating_sub(3);

            let year_selected = my_new_app
                .year_state
                .selected()
                .and_then(|i| my_new_app.see_years.get(i + start))
                .copied()
                .unwrap_or(0);

            my_new_app.save_current_month(year_selected)
                .map_err(|err| std::io::Error::new(
                    std::io::ErrorKind::Other, err.to_string()))?;

            my_new_app.load_the_month(year_selected, target_month)
                .map_err(|err| std::io::Error::new(
                    std::io::ErrorKind::Other, err.to_string()))?;

            //Essa funcao aqui retorna o mouse para a posicao inicial;
            *my_new_app.table_state.offset_mut() = 0;
        }

        ParseCommand::Remove(the_id) => {
            if let Some(the_month_current) = &mut my_new_app.current_month {
                the_month_current.remove_the_id(the_id);
            }
        }

        ParseCommand::Edit { id, field } => {
            if let Some(the_month) = &mut my_new_app.current_month {
                the_month.edit_transation(id, field);
            }
        }

        ParseCommand::Diff { bank_balance, day } => {
            if let Some(the_month_current) = &mut my_new_app.current_month {
                let _ = the_month_current.add_bank_difference(bank_balance, day);
            }
        }

        ParseCommand::Graphic(target_month) => {
            let start = my_new_app.see_years.len().saturating_sub(3);

            if let Some(main_year) = my_new_app
                .year_state
                .selected()
                .and_then(|i| my_new_app.see_years.get(i + start)) {

                    my_new_app.save_current_month(*main_year)
                        .map_err(|error| std::io::Error::new
                            (std::io::ErrorKind::Other, error.to_string()))?;

                    my_new_app.load_the_month(*main_year, target_month)
                        .map_err(|error| std::io::Error::new
                            (std::io::ErrorKind::Other, error.to_string()))?;

                    if let Some(the_month) = &my_new_app.current_month {
                        my_new_app.graphic1_data = Some(GraphicData::from_month(the_month));
                    }

                    my_new_app.screen = Screen::NewGraphic;
                }
        }

        _ => {},
    }

    Ok(())
}

///Commands for the first graphic screen;
pub fn the_events_graphic1(my_new_app: &mut NewApp, chave_code: KeyCode) ->
std::io::Result<()> {

    match chave_code {
        KeyCode::Tab => my_new_app.screen = Screen::Main(Normal),
        KeyCode::Esc => my_new_app.screen = Screen::Main(Normal),
        _ => {},
    }

    Ok(())
}