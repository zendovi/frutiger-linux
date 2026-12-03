use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Manifest {
    pub module: Module,
    pub packages: Packages,
    pub systemd: Systemd,

    #[serde(default)]
    pub dependencies: Dependencies,
}

#[derive(Debug, Deserialize)]
pub struct Module {
    pub id: String,
    pub name: String,
    pub description: String,
    pub enabled_by_default: bool,
}

#[derive(Debug, Deserialize)]
pub struct Packages {
    pub required: Vec<String>,
}

#[derive(Debug, Deserialize, Default)]
pub struct Dependencies {
    #[serde(default)]
    pub required: Vec<String>,

    #[serde(default)]
    pub optional: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct Systemd {
    pub scope: Option<String>,
    pub enable: Vec<String>,
    pub disable: Vec<String>,
}

pub fn load_manifest(
    path: &str,
) -> Result<Manifest, Box<dyn std::error::Error>> {
    let content = std::fs::read_to_string(path)?;
    let manifest: Manifest = toml::from_str(&content)?;

    Ok(manifest)
}
