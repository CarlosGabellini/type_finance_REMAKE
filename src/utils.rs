//Here is the some codes thats could be util for us;

use std::{
    fs::{self, OpenOptions}, 
    io::{self, BufReader, BufWriter, Write}, 
    os::unix::fs::OpenOptionsExt, 
    path::PathBuf
};

use bincode::config;

use crate::my_app::{NewApp, NewFilesSupport};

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
pub fn save_the_file(my_app1: &NewApp) -> Result<(), Box<dyn std::error::Error>> {
    let directory_of_my_app = way_bin_cache()?;

    //Importante isso daqui, basicamente estamos emprestando a struct principal para
    // uma variavel, que eh mais facil trabalhar com ela;
    let the_main_year = match &my_app1.the_main_year {
        Some(main_year) => main_year,
        None => return Err("The main year was not created!".into()),
    };

    let year_for_bin = the_main_year.year;
    let name_of_file = format!("bincode-{}.bin", year_for_bin);

    let full_path_app = directory_of_my_app.join(name_of_file);

    let aarq = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o644)
        .open(&full_path_app)?;

    let mut writter_optmize = BufWriter::new(aarq);
    let cfg = config::standard();

    bincode::encode_into_std_write(the_main_year, &mut writter_optmize, cfg)?;

    //Colocamos o flush aqui para ele capturar erros DEPOIS do bincode;
    writter_optmize.flush()?;
    
    Ok(())
}

pub fn find_the_files() -> Result<Vec<i16>, Box<dyn std::error::Error>> {
    let the_directory = way_bin_cache()?;
    let mut my_files: Vec<i16> = Vec::with_capacity(5);

    for entry in fs::read_dir(the_directory)? {
        let entry = entry?;
        let path = entry.path();

        if path.is_file() {

            if let Some(file_name) = path.file_name().and_then(|n| n.to_str()) {
                if let Some(year) = file_name.strip_prefix("bincode-").and_then(|n| n.strip_suffix(".bin")) {
                    if let Ok(year) = year.parse::<i16>() {
                        my_files.push(year);
                    }
                }
            }
        }
    }

    my_files.sort();
    
    Ok(my_files)
}

pub fn loading_the_file(year: i16) -> Result<NewFilesSupport, Box<dyn std::error::Error>>{
    let directory = way_bin_cache()?;
    let name_of_file = format!("bincode-{}.bin", year);

    let full_path_app = directory.join(name_of_file);

    let aarq = OpenOptions::new()
        .read(true)
        .open(full_path_app)?;

    let mut reader_optime = BufReader::new(aarq);
    let configg1421 = config::standard();

    let loader: NewFilesSupport = bincode::decode_from_std_read(&mut reader_optime, configg1421)?;

    Ok(loader)
}