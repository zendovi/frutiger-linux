use std::collections::{BTreeMap, BTreeSet};

use crate::manifest::Manifest;

pub fn resolve_modules(
    modules: &[Manifest],
    selected: &[String],
) -> Result<Vec<String>, String> {
    let module_map: BTreeMap<&str, &Manifest> = modules
        .iter()
        .map(|module| (module.module.id.as_str(), module))
        .collect();

    let mut visited = BTreeSet::new();
    let mut visiting = BTreeSet::new();
    let mut order = Vec::new();

    for module_id in selected {
        visit(
            module_id,
            &module_map,
            &mut visited,
            &mut visiting,
            &mut order,
        )?;
    }

    Ok(order)
}

fn visit(
    module_id: &str,
    modules: &BTreeMap<&str, &Manifest>,
    visited: &mut BTreeSet<String>,
    visiting: &mut BTreeSet<String>,
    order: &mut Vec<String>,
) -> Result<(), String> {
    if visited.contains(module_id) {
        return Ok(());
    }

    if !visiting.insert(module_id.to_string()) {
        return Err(format!(
            "Circular dependency detected: {module_id}"
        ));
    }

    let module = modules
        .get(module_id)
        .ok_or_else(|| format!("Module not found: {module_id}"))?;

    let mut dependencies = module.dependencies.required.clone();
    dependencies.sort();

    for dependency in dependencies {
        visit(
            &dependency,
            modules,
            visited,
            visiting,
            order,
        )?;
    }

    visiting.remove(module_id);
    visited.insert(module_id.to_string());

    order.push(module_id.to_string());

    Ok(())
}
