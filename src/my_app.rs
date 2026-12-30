//The logic of the app here;

use std::{collections::HashMap};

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
    NewGraphic,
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

    pub graphic1_data: Option<GraphicData>,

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

///Analise do primeiro grafico que iremos montar, essa eh a struct
/// principal para isso;
pub struct GraphicData {
    pub month: u8,
    pub balance_series: Vec<(f64, f64)>,      //Por dia, saldo acumulado;
    pub expense_series: Vec<(f64, f64)>,      //Por dia, gastos do dia;
    pub max_y: f64,
    pub peak_income: Option<(f64, u8)>,     //Valor do dia;
    pub peak_expense: Option<(f64, u8)>,    //Valor negativo do dia;
    pub daily_avg_expense: f64,
    pub categories: Vec<(String, f64, f64)>, //Nome, total e porcentagem;
    pub total_income: f64,
    pub income_count: usize,
    pub total_expense: f64,
    pub expense_count: usize,
    pub final_balance: f64,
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
            graphic1_data: None,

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

        //Se o tamanho do vetor for menor que antes, a gente faz o calculo
        // denovo da balanca;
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

                    //Acessando o campo diretamente para alterar o valor diretamente;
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


        //Somente use essa chamada SEMPRE AO FINAL, para nao baguncar
        // o add_description, que pega o ultimo elemento do vetor;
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

impl GraphicData {
    pub fn from_month(month: &WalletOfMonths) -> Self {
        let mut daily_net = [0.0_f64; 32];     // índice 1..=31
        let mut daily_exp = [0.0_f64; 32];
        let mut cat_totals: HashMap<String, f64> = HashMap::new();

        let mut total_income = 0.0;
        let mut income_count = 0;
        let mut total_expense = 0.0;
        let mut expense_count = 0;

        let mut peak_income: Option<(f64, u8)> = None;
        let mut peak_expense: Option<(f64, u8)> = None;

        for tx in &month.financial_transations {
            let day = (tx.date as usize).clamp(1, 31);
            daily_net[day] += tx.value;

            //Para transacoes positivas, ou seja, o que entra;
            if tx.value >= 0.0 {
                total_income += tx.value;
                income_count += 1;

                if peak_income.map_or(true, |(v, _)| tx.value > v) {
                    peak_income = Some((tx.value, tx.date));
                }

            //Aqui serve agora para as transacoes negativas, o quanto entrou;
            } else {
                let abs_val = tx.value.abs();
                daily_exp[day] += abs_val;
                total_expense += abs_val;
                expense_count += 1;

                if peak_expense.map_or(true, |(v, _)| tx.value < v) {
                    peak_expense = Some((tx.value, tx.date));
                }

                let cat = if tx.category.is_empty() {
                    "outros".to_string()

                } else {
                    tx.category.clone()
                };


                *cat_totals.entry(cat).or_insert(0.0) += abs_val;
            }
        }

        let mut balance_series = Vec::with_capacity(31);
        let mut expense_series = Vec::with_capacity(31);
        let mut running = 0.0;
        let mut max_y = 10.0_f64;

        for day in 1..=31 {
            running = utils::arredondamento_2dig(running + daily_net[day]);
            balance_series.push((day as f64, running));
            expense_series.push((day as f64, daily_exp[day]));

            if running > max_y {
                max_y = running;
            }
            if daily_exp[day] > max_y {
                max_y = daily_exp[day];
            }
        }

        let mut categories: Vec<(String, f64, f64)> = cat_totals
            .into_iter()
            .map(|(name, total)| {

                //Calculo da porcentagem em relacao ao total das despesas;
                let pct = if total_expense > 0.0 {
                    (total / total_expense) * 100.0
                } else {
                    0.0
                };
                
                (name, utils::arredondamento_2dig(total), pct)
            })
            .collect();

        // Maiores despesas primeiro (como no seu modelo)
        categories.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

        Self {
            month: month.month,
            balance_series,
            expense_series,
            max_y: (max_y * 1.1).ceil(),
            peak_income,
            peak_expense,
            daily_avg_expense: -(total_expense / 31.0),
            categories,
            total_income: utils::arredondamento_2dig(total_income),
            income_count,
            total_expense: utils::arredondamento_2dig(total_expense),
            expense_count,
            final_balance: month.final_balance,
        }
    }
}