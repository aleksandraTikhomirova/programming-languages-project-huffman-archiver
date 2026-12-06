use std::env;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;
use std::process::ExitCode;

fn run() -> Result<(), String> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    if args.is_empty() || (args.len() == 1 && (args[0] == "--help" || args[0] == "-h")) {
        println!("HAF — архиватор Хаффмана");
        println!("Сжатие:    haf compress <файл> <архив.haf>");
        println!("Распаковка: haf decompress <архив.haf> <файл>");
        return Ok(());
    }
    if args.len() != 3 {
        return Err("Нужны команда и два пути. Справка: haf --help".into());
    }
    if args[0] != "compress" && args[0] != "decompress" {
        return Err("Неизвестная команда".into());
    }
    let input = Path::new(&args[1]);
    let output = Path::new(&args[2]);
    let archive_path = if args[0] == "compress" { output } else { input };
    if archive_path.extension().is_none_or(|ext| ext != "haf") {
        return Err("У архива должно быть расширение .haf".into());
    }
    let data = fs::read(input).map_err(|error| format!("Не удалось прочитать файл: {error}"))?;
    let result = if args[0] == "compress" {
        haf::archive::compress(&data)?
    } else {
        return Err("Распаковка появится на следующем этапе".into());
    };
    //create_new не позволяет случайно перезаписать существующий файл
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output)
        .map_err(|error| format!("Не удалось создать файл (выбери свободное имя): {error}"))?;
    if let Err(error) = file.write_all(&result).and_then(|()| file.sync_all()) {
        drop(file);
        fs::remove_file(output).map_err(|cleanup| {
            format!("Ошибка записи: {error}. Не удалось удалить неполный файл: {cleanup}")
        })?;
        return Err(format!("Ошибка записи: {error}"));
    }
    println!("Готово: {} байт → {} байт", data.len(), result.len());
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Ошибка: {error}");
            ExitCode::FAILURE
        }
    }
}
