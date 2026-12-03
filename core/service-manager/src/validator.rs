
use crate::manifest::Manifest;

pub fn validate(manifest: &Manifest) -> Result<(), String> {
    if manifest.module.id.trim().is_empty() {
        return Err("Module ID cannot be empty".into());
    }

    if manifest.module.name.trim().is_empty() {
        return Err("Module name cannot be empty".into());
    }

    if manifest.packages.required.is_empty() {
        return Err("Module must declare at least one package".into());
    }

    if let Some(scope) = &manifest.systemd.scope {
        if scope != "system" && scope != "user" {
            return Err(format!("Invalid systemd scope: {scope}"));
        }
    }

    Ok(())
}
