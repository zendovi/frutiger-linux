use std::fs;
use std::path::Path;

use crate::manifest::{load_manifest, Manifest};
use crate::validator::validate;

pub fn discover_modules(directory: &str) -> Vec<Manifest> {
    let path = Path::new(directory);

    let entries = match fs::read_dir(path) {
        Ok(entries) => entries,
        Err(error) => {
            eprintln!("Failed to read modules directory: {error}");
            return Vec::new();
        }
    };

    println!("Discovering modules...\n");

    let mut modules = Vec::new();
    let mut discovered = 0;
    let mut invalid = 0;

    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => {
                eprintln!("Directory entry error: {error}");
                invalid += 1;
                continue;
            }
        };

        let module_path = entry.path();

        if !module_path.is_dir() {
            continue;
        }

        let manifest_path = module_path.join("module.toml");

        if !manifest_path.is_file() {
            continue;
        }

        discovered += 1;

        let manifest_path_string = manifest_path.to_string_lossy();

        match load_manifest(&manifest_path_string) {
            Ok(manifest) => match validate(&manifest) {
                Ok(()) => {
                    println!("[OK] {}", manifest.module.id);
                    modules.push(manifest);
                }
                Err(error) => {
                    println!("[INVALID] {}", manifest.module.id);
                    println!("  Reason: {error}");
                    invalid += 1;
                }
            },
            Err(error) => {
                println!("[ERROR] {}", manifest_path.display());
                println!("  Reason: {error}");
                invalid += 1;
            }
        }
    }

    println!("\nDiscovery completed.");
    println!("{discovered} manifests discovered.");
    println!("{} valid.", modules.len());
    println!("{invalid} invalid.");

    modules
}
