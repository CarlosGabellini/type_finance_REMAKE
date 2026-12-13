//The beggin;

use std::error::Error;

use bincode::{Decode, Encode};
use ratatui::widgets::ListState;
use time::{Date};

use crate::{my_app::Screen::WelcomeYear, utils::{self}};

pub const MONTHS_IN_YEAR: [&str; 12] = [
    "January", "February", "March", "April", "May", 
    "June", "July", "August", "September", "October", "November", 
    "December"
];

// Tela de selecao do menu para os nossos apps;
#[derive(Debug, PartialEq, Clone)]
pub enum MainState {
    Normal,
    Command(String),            //Vamos fazer todos os nossos comandos por esse enum;
}

#[derive(Debug, PartialEq, Clone)]        //Agora entendo por que devo usar isso;
pub enum Screen {
    WelcomeYear, //The first screen that user will see;
    Main(MainState),
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum InputMode {
    Normal,
    Command,
}

pub struct NewApp {
    pub should_quit: bool,
    pub screen: Screen,
    pub see_years: Vec<i16>,
    pub the_main_year: Option<NewFilesSupport>,
    pub year_state: ListState,

    pub new_welcome: WelcomeYInput,     //Para a tela de inicio;
}

pub struct WelcomeYInput {
    pub input_mode: InputMode,
    pub command_input: String,
}

#[derive(Debug, Clone, Encode, Decode)]
pub struct NewFilesSupport {
    pub year: i16,
    pub wallet_of_months: Vec<WalletOfMonths>,
}

#[derive(Debug, Clone, Encode, Decode)]
pub struct WalletOfMonths {
    pub month: u8,
    pub initial_balance: f64,
    pub final_balance: f64,
    pub financial_transations: Vec<FinancialTransation>,
    pub next_id: u32,           //This is better because every month have your own id counter.
}

#[derive(Debug, Clone, Encode, Decode)]
pub struct FinancialTransation {
    pub value: f64,
    #[bincode(with_serde)]
    pub date: Date,
    pub description: String,
    pub id: u32,
    pub category: String,
}

impl NewApp {
    pub fn new() -> Self {
        let mut year_state = ListState::default();
        year_state.select(Some(0));
        
        Self {
            should_quit: false,
            screen: WelcomeYear,
            see_years: Vec::new(),
            the_main_year: None,
            year_state,

            //Essa struct somente serve PARA UMA TELA, que seria o WelcomeYear;
            new_welcome: WelcomeYInput { 
                input_mode: InputMode::Normal, 
                command_input: String::new(),
            }
        }
    }

    pub fn set_the_main_year(&mut self, year: i16) -> Result<(), Box<dyn Error>> {
        let full_path = utils::way_bin_cache()?.join(format!("bincode-{}.bin", year));

        if full_path.exists() {
            let loaded = utils::loading_the_file(year)?;
            self.the_main_year = Some(loaded);
        } else {
            self.the_main_year = Some(NewFilesSupport::new(year));
            utils::save_the_file(self)?;
        }

        //Ja faz automaticamente para ambas as funcoes do events.rs a criacao;
        if let Some(year_data) = &mut self.the_main_year {
            if year_data.wallet_of_months.is_empty() {
                let mut first_month = WalletOfMonths::new();
                first_month.next_month();
                year_data.wallet_of_months.push(first_month);
            }
        }

        Ok(())
    }
}

impl NewFilesSupport {
    pub fn new(chose_year: i16) -> Self {
        Self {
            year: chose_year,
            wallet_of_months: Vec::new(),
        }
    }
}

impl WalletOfMonths {
    pub fn new() -> Self {
        Self { 
            month: 0, 
            initial_balance: 0.0, 
            final_balance: 0.0,
            financial_transations: Vec::new(),
            next_id: 1,
        }
    }

    pub fn next_month(&mut self) {
        if self.month >= 12 || self.month == 0 {
            self.month = 1;
        } else {
            self.month += 1;
        }
    }

    pub fn add_new_transation(&mut self, value: f64, date: Date) {
        let new_id = self.next_id;
        self.next_id += 1;
        self.financial_transations.push(FinancialTransation::new(value, date, new_id));


        //Colocando o calculo aqui para nao ficar se repetindo no Draw a 60 vezes;
        self.final_balance = self.calculate_final_balance();
    }

    pub fn add_descrition(&mut self, description: String) {
        if let Some(last) = self.financial_transations.last_mut() {
            last.new_description(description);
        }
    }

    pub fn calculate_final_balance(&self) -> f64 {
        let my_finances_transations = &self.financial_transations;

        //O coracao da soma e do calculo final aqui!
        let sum_finances: f64 = my_finances_transations.iter()
            .fold(self.initial_balance, |total, f| 
                utils::arredondamento_2dig(total) + utils::arredondamento_2dig(f.value)
            );

        utils::arredondamento_2dig(sum_finances)
    }
}

impl FinancialTransation {
    pub fn new(value: f64, date: Date, new_id: u32) -> Self {
        Self { 
            value: utils::arredondamento_2dig(value), 
            date, 
            description: String::from(""), 
            id: new_id,
            category: String::new(),
        }
    }

    pub fn new_description(&mut self, description: String) {
        self.description = description;
    }
}