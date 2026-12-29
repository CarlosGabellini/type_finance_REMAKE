//The logic of the app here;

use bincode::{Decode, Encode};
use ratatui::widgets::{ListState, TableState};

use crate::{
    luacmd::LuaParser,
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
    Command { input: String, cursor: u32 },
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
    pub table_state: TableState,
    pub lua_parser: LuaParser, //Criando a VM do lua a partir daqui;

    pub new_welcome: WelcomeYInput, //Para a tela de inicio;
}

pub struct WelcomeYInput {
    pub input_mode: InputMode,
    pub command_input: String,
}

#[derive(Debug, Clone, Encode, Decode)]
pub struct WalletOfMonths {
    pub month: u8,
    pub final_balance: f64,
    pub financial_transations: Vec<FinancialTransation>,
    pub next_id: u32,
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
    pub fn new() -> Result<Self, mlua::Error> {
        let mut year_state = ListState::default();
        year_state.select(Some(0));

        Ok(Self {
            should_quit: false,
            screen: WelcomeYear,
            year_state,
            current_month: None,
            see_years: Vec::new(),
            table_state: TableState::default().with_offset(0),
            lua_parser: LuaParser::new()?,

            //Essa struct somente serve PARA UMA TELA, que seria o WelcomeYear;
            new_welcome: WelcomeYInput {
                input_mode: InputMode::Normal,
                command_input: String::new(),
            },
        })
    }

    //Nessa funcao vamos carregar o ano com o primeiro mes por enquanto;
    pub fn open_the_year(&mut self, year: i16) -> 
    Result<(), Box<dyn std::error::Error>> {
        //Aqui vai chamar a funcao para carregar ou criar os 12 meses, basicamente
        // verificamos sempre se os 12 meses existem no diretorio;

        utils::create_all_months(year)?;
        self.load_the_month(year, 1)
    }

    pub fn load_the_month(&mut self, year: i16, month: u8) 
    -> Result<(), Box<dyn std::error::Error>> {
        //Basicamente isso daqui limita o valor entre 1 e 12,
        // funciona como se fosse um if else simples;
        let clamped_month = month.clamp(1, 12);
        let loaded_month = utils::loading_the_month(year, clamped_month)?;

        //Agora nao prescisamos checar se existe mais, simplesmente
        // criamos os arquivos dos 12 meses de uma vez, a transicao
        // fica bem mais facil.

        self.current_month = Some(loaded_month);
        Ok(())
    }

    pub fn save_current_month(&self, year: i16) -> 
    Result<(), Box<dyn std::error::Error>> {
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
            final_balance: 0.0,
            next_id: 0,
            financial_transations: Vec::new(),
        }
    }

    pub fn add_new_transation(&mut self, value: f64, date: u8) {
        //Calculando o id antes de dar o push para uma nova transacao;
        self.next_id += 1;
        //-----------------------------------------------------------------
        // A partir daqui podemos dar um push e fazer uma nova transacao;
        //-----------------------------------------------------------------

        self.financial_transations
            .push(FinancialTransation::new(value, date, self.next_id));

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
            .fold(utils::arredondamento_2dig(0.00), |total, f| {
                utils::arredondamento_2dig(total + utils::arredondamento_2dig(f.value))
            });

        utils::arredondamento_2dig(sum_finances)
    }

    pub fn remove_the_id(&mut self, the_id: u32) -> bool {
        let before_len = self.financial_transations.len();

        //Basicamente esse iterador aqui somente permanece as structs
        // que tem um ID diferente do especificado, e como id eh algo
        // unico, a gente somente vai conseguir remover o id selecionado;
        self.financial_transations.retain(|f| f.id != the_id);

        let removed = self.financial_transations.len() < before_len;

        if removed {
            self.final_balance = self.calculate_final_balance();
        }

        removed
    }

    pub fn edit_transation(&mut self, id: u32, field: crate::luacmd::EditField) -> bool {
        //Aqui criamos uma funcao que acha o ID selecionado a
        // partir de um iterador.
        if let Some(tx) = self.financial_transations.iter_mut().find(|t| t.id == id) {
            match field {
                crate::luacmd::EditField::Value(v) => {
                    tx.value = utils::arredondamento_2dig(v);
                    self.final_balance = self.calculate_final_balance();
                }

                crate::luacmd::EditField::Category(c) => tx.category = c,
                crate::luacmd::EditField::Description(d) => tx.description = d,
                crate::luacmd::EditField::Date(d) => {
                    tx.date = d;
                    self.sort_by_date();
                },
            }
            
            return true;
        }

        //Se nao conseguimos alterar ou ficou errado, isso retornara um false!
        false
    }

    pub fn add_bank_difference(&mut self, bal_bank: f64, day: u8)
    -> Result<(), String> {

        if let Some(exist) = self.financial_transations
            .iter()
            .find(|t| t.category.eq_ignore_ascii_case("difference")) {

            return Err(
                format!("This month already has a diff! id -> {}", exist.id)
            );
        }

        let diff = utils::arredondamento_2dig(bal_bank - self.final_balance);

        if diff.abs() < 0.005 {
            return Err("bank balance is equal final balance!".to_string());
        }

        self.add_new_transation(diff, day);
        self.add_descrition(String::from("Bank balance adjustment"));

        if let Some(last) = self.financial_transations.last_mut() {
            last.category = String::from("difference");
        }

        self.sort_by_date();
        
        Ok(())
    }

    ///Organiza o nosso vetor a partir das datas, ideal para olhar
    /// em ordem cronologica;
    pub fn sort_by_date(&mut self) {
        self.financial_transations.sort_unstable_by_key(|ft| (ft.date, ft.id));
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
