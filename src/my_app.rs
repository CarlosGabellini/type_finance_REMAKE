//The beggin;

use time::{Date};

use crate::{my_app::Screen::WelcomeYear, utils};

pub const MONTHS_IN_YEAR: [&str; 12] = [
    "January", "February", "March", "April", "May", 
    "June", "July", "August", "September", "October", "November", 
    "December"
];

#[derive(Debug, PartialEq)]
pub enum Screen {
    WelcomeYear, //The first screen that user will see;
    Main,
}

pub struct NewApp {
    pub should_quit: bool,
    pub screen: Screen,
    pub see_year: Vec<i16>,
    pub the_main_year: Option<NewFilesSupport>,
}

pub struct NewFilesSupport {
    pub years: i16,
    pub wallet_of_months: Vec<WalletOfMonths>,
}

pub struct WalletOfMonths {
    pub month: u8,
    pub initial_balance: f64,
    pub final_balance: f64,
    pub financial_transations: Vec<FinancialTransation>,
    pub next_id: u32,           //This is better because every month have your own id counter.
}

pub struct FinancialTransation {
    pub value: f64,
    pub date: Date,
    pub description: String,
    pub id: u32,
}

impl NewApp {
    pub fn new() -> Self {
        Self {
            should_quit: false,
            screen: WelcomeYear,
            see_year: vec![0],
            the_main_year: None,
        }
    }
}

impl NewFilesSupport {
    pub fn new(years_choosen: i16) -> Self {
        Self {
            years: years_choosen,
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

    pub fn add_new_transation(&mut self, value: f64, date: Date) {
        let new_id = self.next_id;
        self.next_id += 1;
        self.financial_transations.push(FinancialTransation::new(value, date, new_id));
    }

    pub fn add_descrition(&mut self, description: String) {
        if let Some(last) = self.financial_transations.last_mut() {
            last.new_description(description);
        }
    }
}

impl FinancialTransation {
    pub fn new(value: f64, date: Date, new_id: u32) -> Self {
        Self { 
            value: utils::arredondamento_2dig(value), 
            date, 
            description: String::from(""), 
            id: new_id 
        }
    }

    pub fn new_description(&mut self, description: String) {
        self.description = description;
    }
}