use std::env;
use std::process::ExitCode;

fn print_help() {
    println!("HAF - файловый архиватор на основе алгоритма Хаффмана");
    println!();
    println!("Сжатие: haf compress <исходный файл> <архив.haf>");
    println!("Распаковка: haf decompress <архив.haf> <выходной файл>");
}

fn run() -> Result<(), String> {
    let args: Vec<_> = env::args_os().skip(1).collect();

    if args.is_empty() || (args.len() == 1 && (args[0] == "--help" || args[0] == "-h")) {
        print_help();
        return Ok(());
    }

    if args.len() != 3 {
        return Err(
            "Нужны команда, путь к входному файлу и путь к выходному файлу. Справка: haf --help"
                .into(),
        );
    }

    if args[0] == "compress" || args[0] == "decompress" {
        return Err("Это начальный каркас проекта. Сжатие и распаковка ещё не реализованы".into());
    }

    Err("Неизвестная команда. Используйте compress или decompress".into())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("Ошибка: {message}");
            ExitCode::FAILURE
        }
    }
}
