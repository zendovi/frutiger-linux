
mod manifest;
mod validator;
mod discovery;
mod resolver;

use discovery::discover_modules;
use resolver::resolve_modules;

fn main() {
    println!("Frutiger Service Manager");
    println!("========================\n");

    let modules_directory = "../services/modules";

    let modules = discover_modules(modules_directory);

    let mut selected: Vec<String> = modules
        .iter()
        .filter(|module| module.module.enabled_by_default)
        .map(|module| module.module.id.clone())
        .collect();

    selected.sort();

    println!("\nResolving dependencies...\n");

    match resolve_modules(&modules, &selected) {
        Ok(order) => {
            println!("Configuration plan:");

            for (index, module) in order.iter().enumerate() {
                println!("{}. {}", index + 1, module);
            }

            println!("\nDependency resolution completed.");
        }

        Err(error) => {
            eprintln!("Dependency resolution failed: {error}");
        }
    }
}
