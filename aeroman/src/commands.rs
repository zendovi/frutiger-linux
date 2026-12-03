pub fn help() {
    println!(
        "
AeroMan — Frutiger Linux Package Manager

USAGE:
    aeroman <COMMAND> [ARGUMENTS]

COMMANDS:
    help                  Exibe esta ajuda
    version               Exibe a versão
    info                  Informações do AeroMan
    search <PACKAGE>      Pesquisa um pacote
    install <PACKAGE>     Prepara a instalação
    remove <PACKAGE>      Prepara a remoção
"
    );
}

pub fn version() {
    println!("AeroMan v0.1.0");
}

pub fn info() {
    println!("AeroMan — Frutiger Linux Package Manager");
    println!("Versão: 0.1.0");
    println!("Linguagem: Rust");
    println!("Status: Em desenvolvimento");
}

pub fn search(package: &str) {
    println!("Pesquisando pacote: {package}");
    println!("Pesquisa real ainda não implementada.");
}

pub fn install(package: &str) {
    println!("Pacote solicitado para instalação: {package}");
    println!("Instalação real ainda não implementada.");
}

pub fn remove(package: &str) {
    println!("Pacote solicitado para remoção: {package}");
    println!("Remoção real ainda não implementada.");
}
