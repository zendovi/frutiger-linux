use std::process;

use crate::commands;

pub fn run(args: Vec<String>) {
    let command = args.get(1).map(String::as_str);
    let package = args.get(2).map(String::as_str);

    match command {
        Some("help") | None => {
            commands::help();
        }

        Some("version") => {
            commands::version();
        }

        Some("info") => {
            commands::info();
        }

        Some("search") => {
            match package {
                Some(name) => commands::search(name),
                None => {
                    eprintln!("Erro: informe o nome do pacote.");
                    process::exit(2);
                }
            }
        }

        Some("install") => {
            match package {
                Some(name) => commands::install(name),
                None => {
                    eprintln!("Erro: informe o nome do pacote.");
                    process::exit(2);
                }
            }
        }

        Some("remove") => {
            match package {
                Some(name) => commands::remove(name),
                None => {
                    eprintln!("Erro: informe o nome do pacote.");
                    process::exit(2);
                }
            }
        }

        Some(unknown) => {
            eprintln!("AeroMan: comando desconhecido: {unknown}");
            eprintln!("Use 'aeroman help' para ver os comandos.");
            process::exit(2);
        }
    }
}
