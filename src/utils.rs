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

///Returns the path to the cache directory of the application.
pub fn way_bin_cache() -> io::Result<PathBuf> {
    let mut directory_of_my_app = dirs::cache_dir()
        .ok_or_else(|| io::ErrorKind::NotFound)?;

    //Extremamente importante ser o remake para nao confundir com o original;
    directory_of_my_app.push("type_finance_remake");

    //Se ja existir ou ja tiver criado da no mesmo!
    fs::create_dir_all(&directory_of_my_app)?;
    Ok(directory_of_my_app)
}

/// Save the file in way of full path, using bincode to serialize the data.
pub fn save_the_month(year: i16, month_data: &WalletOfMonths) -> Result<(), Box<dyn std::error::Error>> {
    let directory_of_my_app = way_bin_cache()?;
    let name_of_file = format!("bincode-{}-{:02}.bin", year, month_data.month);
    let full_path_app = directory_of_my_app.join(name_of_file);
    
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
    let the_directory = way_bin_cache()?;
    let mut my_files: Vec<i16> = Vec::with_capacity(5);

    for entry in fs::read_dir(the_directory)? {
        let entry = entry?;
        let path = entry.path();

        if path.is_file() {

            if let Some(file_name) = path.file_name().and_then(|f| f.to_str()) {
                if let Some(rest) = file_name
                    .strip_prefix("bincode-")
                    .and_then(|f| f.strip_suffix(".bin"))

                {
                    if let Some((year_str, _)) = rest.split_once('-') {
                        if let Ok(year) = year_str.parse::<i16>() {
                            my_files.push(year);
                        }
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

    let directory_of = way_bin_cache()?;
    let name_of_file = format!("bincode-{}-{:02}.bin", year, month);

    //directory_of ainda existe, a gente somente cria uma nova variavel
    // com um novo caminho;
    let full_path = directory_of.join(name_of_file);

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