//Here is the main funcion of events;

use ratatui::crossterm::event::{
    self, Event::{self}, 
    KeyCode, 
    KeyModifiers
};

use crate::{luacmd::{LuaParser, ParseCommand}, my_app::{
    InputMode, 
    MainState::{self, Normal}, 
    NewApp, 
    Screen
}};

pub fn events_on_terminal(new_app: &mut NewApp) -> std::io::Result<()> {
    if let Event::Key(new_key) = event::read()? {

        //Teclas globais que valem em qualquer lugar;
        if new_key.code == KeyCode::Char('q') && new_key.modifiers
            .contains(KeyModifiers::CONTROL) {
            new_app.should_quit = true;
            return Ok(());
        }

        match new_app.screen {
            Screen::WelcomeYear => welcome_year_events(new_app, new_key.code)?,
            Screen::Main(_) => events_on_the_main(new_app, new_key.code)?,
        }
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

            //Entra primeiramente no mes de janeiro;
            my_new_app.load_the_month(put_year, 1_u8)
                .map_err(|err| std::io::Error::new(
                    std::io::ErrorKind::Other, err.to_string()))?;

            my_new_app.save_current_month(put_year)
                .map_err(|err| std::io::Error::new(
                    std::io::ErrorKind::Other, err.to_string()))?;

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
                *state = MainState::Command(String::new());
            }

            //Colocando a opcao de voltar ao menu;
            KeyCode::Esc => { my_new_app.screen = Screen::WelcomeYear; },
    
            _ => {}
        }

        MainState::Command(input) => match chave_code {
            KeyCode::Esc => {
                *state = MainState::Normal;
            }

            KeyCode::Backspace => {
                input.pop();
            }

            KeyCode::Char(c) => { input.push(c); }

            KeyCode::Enter => {
                let cmd_text = input.clone();
                enter_command_lua(my_new_app, &cmd_text)?;
                my_new_app.screen = Screen::Main(Normal);
            }

            _ => {},
        }
    }

    Ok(())
}

fn enter_command_lua(my_new_app: &mut NewApp, input: &str) -> std::io::Result<()> {

    let parser = LuaParser::new()
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::Other, 
            error.to_string()))?;

    match parser.parse(input) {
        ParseCommand::Add { value, category, date, description,} => {
            if let Some(month) = &mut my_new_app.current_month {
                //Coracao da logica para entrar uma nova transacao;
                month.add_new_transation(value, date);
                month.add_descrition(description);

                if let Some(last) = month.financial_transations.last_mut() {
                    last.category = category;
                }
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

        _ => {},
    }

    Ok(())
}