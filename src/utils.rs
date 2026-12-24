//Here is the some codes thats could be util for us;

use std::{
    fs::{self, OpenOptions}, 
    io::{self, BufReader, BufWriter, Write}, 
    os::unix::fs::OpenOptionsExt, 
    path::PathBuf
};

use bincode::config;

use crate::my_app::{WalletOfMonths};

/// Function that rounds a `f64` value to 2 decimal places.
pub fn arredondamento_2dig(valor: f64) -> f64 {
    (valor * 100.0_f64).round() / 100.0_f64
}

///Retorna o caminho da pasta data, para guardamos os dados de nossa aplicacao,
/// geralmente isso fica em .local/share/, deixamos la para reduzir o risco de
/// apagar os nossos dados do disco
pub fn way_bin_data() -> io::Result<PathBuf> {
    let mut directory_of_my_app = dirs::data_dir()
        .ok_or_else(|| io::ErrorKind::NotFound)?;

    //Extremamente importante ser o remake para nao confundir com o original;
    directory_of_my_app.push("type_finance_remake");

    //Se ja existir ou ja tiver criado da no mesmo!
    fs::create_dir_all(&directory_of_my_app)?;
    Ok(directory_of_my_app)
}

pub fn directory_of_years(year: i16) -> io::Result<PathBuf> {
    let mut directory_of_app = way_bin_data()?;

    //Adicionando os anos a partir daqui;
    let name_of_new_directory = format!("year-{}", year);
    directory_of_app.push(name_of_new_directory);

    //Se ja existir ou criar tanto faz;
    fs::create_dir_all(&directory_of_app)?;
    Ok(directory_of_app)
}

//Alias para nao deixar muito verboso;
fn month_file_path(year: i16, month: u8) -> io::Result<PathBuf> {
    let dir = directory_of_years(year)?;
    Ok(dir.join(format!("bincode-{}-{:02}.bin", year, month)))
}

/// Save the file in way of full path, using bincode to serialize the data.
pub fn save_the_month(year: i16, month_data: &WalletOfMonths) -> 
Result<(), Box<dyn std::error::Error>> {
    let full_path_app = month_file_path(year, month_data.month)?;
    
    let aarq = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o644)
        .open(&full_path_app)?;

    let mut writter_optmizer = BufWriter::new(aarq);
    let config_new = config::standard();

    bincode::encode_into_std_write(month_data, &mut writter_optmizer, config_new)?;

    writter_optmizer.flush()?;

    Ok(())
}

pub fn find_the_files() -> Result<Vec<i16>, Box<dyn std::error::Error>> {
    let the_directory = way_bin_data()?;
    let mut my_files: Vec<i16> = Vec::with_capacity(5);

    for entry in fs::read_dir(the_directory)? {
        let entry = entry?;
        let path = entry.path();

        if path.is_dir() {
            if let Some(dir_name) = path.file_name().and_then(|n| n.to_str()) {
                if let Some(year_str) = dir_name.strip_prefix("year-") {
                    if let Ok(year14) = year_str.parse::<i16>() {
                        my_files.push(year14);
                    }
                }
            }
        }
    }

    my_files.sort();
    my_files.dedup();           //Remove anos duplicados aqui;
    
    Ok(my_files)
}

pub fn loading_the_month(year: i16, month: u8) -> 
Result<WalletOfMonths, Box<dyn std::error::Error>> {

    let full_path = month_file_path(year, month)?;

    let aarq = OpenOptions::new()
        .read(true)
        .open(&full_path)?;

    //Criando o BufReader para otimizacao;
    let mut reader = BufReader::new(aarq);

    //Criando a config aqui para o bincode;
    let new_config_0 = config::standard();

    let loader: WalletOfMonths = bincode::decode_from_std_read(&mut reader, 
        new_config_0)?;

    Ok(loader)
}

///Criando todos os meses de uma vez, fica melhor para arquitetura.
pub fn create_all_months(year: i16) -> Result<(), Box<dyn std::error::Error>> {
    for month_created in 1..=12_u8 {
        let path = month_file_path(year, month_created)?;

        if !path.exists() {
            let mut empty_month = WalletOfMonths::new();
            empty_month.month = month_created;
            save_the_month(year, &empty_month)?;
        }
    }

    Ok(())
}