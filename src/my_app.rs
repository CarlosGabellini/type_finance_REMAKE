//The logic of the app here;

use bincode::{Decode, Encode};
use ratatui::widgets::ListState;

use crate::{
    my_app::Screen::WelcomeYear,
    utils::{self},
};

pub const MONTHS_IN_YEAR: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

// Tela de selecao do menu para os nossos apps;
#[derive(Debug, PartialEq, Clone)]
pub enum MainState {
    Normal,
    Command(String), //Vamos fazer todos os nossos comandos por esse enum;
}

#[derive(Debug, PartialEq, Clone)] //Agora entendo por que devo usar isso;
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
    pub year_state: ListState,
    pub current_month: Option<WalletOfMonths>, //Lazy loading, mechendo com meses;

    pub new_welcome: WelcomeYInput, //Para a tela de inicio;
}

pub struct WelcomeYInput {
    pub input_mode: InputMode,
    pub command_input: String,
}

#[derive(Debug, Clone, Encode, Decode)]
pub struct WalletOfMonths {
    pub month: u8,
    pub initial_balance: f64,
    pub final_balance: f64,
    pub financial_transations: Vec<FinancialTransation>,
}

#[derive(Debug, Clone, Encode, Decode)]
pub struct FinancialTransation {
    pub value: f64,
    pub date: u8,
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
            year_state,
            current_month: None,
            see_years: Vec::new(),

            //Essa struct somente serve PARA UMA TELA, que seria o WelcomeYear;
            new_welcome: WelcomeYInput {
                input_mode: InputMode::Normal,
                command_input: String::new(),
            },
        }
    }

    //Nessa funcao vamos carregar o ano com o primeiro mes por enquanto;
    pub fn open_the_year(&mut self, year: i16) -> Result<(), Box<dyn std::error::Error>> {
        self.load_the_month(year, 1)
    }

    pub fn load_the_month(
        &mut self,
        year: i16,
        month: u8,
    ) -> Result<(), Box<dyn std::error::Error>> {
        //Basicamente isso daqui limita o valor entre 1 e 12,
        // funciona como se fosse um if else simples;
        let clamped_month = month.clamp(1, 12);

        let month_path =
            utils::way_bin_cache()?.join(format!("bincode-{}-{:02}.bin", year, clamped_month));

        let loaded_month = if month_path.exists() {
            utils::loading_the_month(year, clamped_month)?
        } else {
            let mut new_month = WalletOfMonths::new();
            new_month.month = clamped_month;
            new_month
        };

        self.current_month = Some(loaded_month);
        Ok(())
    }

    pub fn save_current_month(&self, year: i16) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(month_data) = &self.current_month {
            utils::save_the_month(year, month_data)?;
        }

        Ok(())
    }
}

impl WalletOfMonths {
    pub fn new() -> Self {
        Self {
            month: 0,
            initial_balance: 0.0,
            final_balance: 0.0,
            financial_transations: Vec::new(),
        }
    }

    pub fn next_month(&mut self) {
        if self.month >= 12 || self.month == 0 {
            self.month = 1;
        } else {
            self.month += 1;
        }
    }

    pub fn add_new_transation(&mut self, value: f64, date: u8) {
        //Calculando o id antes de dar o push para uma nova transacao;
        let new_id = catch_new_id(self);

        //-----------------------------------------------------------------
        // A partir daqui podemos dar um push e fazer uma nova transacao;
        //-----------------------------------------------------------------

        self.financial_transations
            .push(FinancialTransation::new(value, date, new_id));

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
        let sum_finances: f64 = my_finances_transations
            .iter()
            .fold(self.initial_balance, |total, f| {
                utils::arredondamento_2dig(total) + utils::arredondamento_2dig(f.value)
            });

        utils::arredondamento_2dig(sum_finances)
    }
}

impl FinancialTransation {
    pub fn new(value: f64, my_date: u8, id: u32) -> Self {
        Self {
            value: utils::arredondamento_2dig(value),
            date: my_date,
            description: String::from(""),
            id,
            category: String::new(),
        }
    }

    pub fn new_description(&mut self, description: String) {
        self.description = description;
    }
}

///Retorna o maior ID para colocarmos na proxima transacao, percorre o vetor inteiro,
/// a
fn catch_new_id(wallet: &WalletOfMonths) -> u32 {
    //Vamos colocar um novo ID a partir daqui!

    let mut new_id: u32 = 0;

    for financial in &wallet.financial_transations {
        if new_id < financial.id {
            new_id = financial.id;
        } else {
            continue;
        }
    }

    new_id + 1
}
