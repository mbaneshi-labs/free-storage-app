use color_eyre::eyre::{Result, eyre};

pub fn show() -> Result<()> {
    let config = fs_core::config::load();
    let toml_str = toml::to_string_pretty(&config)
        .map_err(|e| eyre!("failed to serialize config: {e}"))?;
    println!("{toml_str}");
    Ok(())
}

pub fn path() -> Result<()> {
    println!("{}", fs_core::config::config_path().display());
    Ok(())
}

pub fn init() -> Result<()> {
    let path = fs_core::config::config_path();
    match fs_core::config::create_default_config() {
        Ok(true) => {
            eprintln!("Created default config at {}", path.display());
        }
        Ok(false) => {
            eprintln!("Config already exists at {}", path.display());
        }
        Err(e) => {
            return Err(eyre!("failed to create config: {e}"));
        }
    }
    Ok(())
}

pub fn edit() -> Result<()> {
    let path = fs_core::config::config_path();
    if !path.exists() {
        fs_core::config::create_default_config()
            .map_err(|e| eyre!("failed to create default config: {e}"))?;
        eprintln!("Created default config at {}", path.display());
    }

    let editor = std::env::var("EDITOR")
        .or_else(|_| std::env::var("VISUAL"))
        .unwrap_or_else(|_| "vi".into());

    let status = std::process::Command::new(&editor)
        .arg(&path)
        .status()
        .map_err(|e| eyre!("failed to launch editor '{editor}': {e}"))?;

    if !status.success() {
        return Err(eyre!("editor exited with status {status}"));
    }
    Ok(())
}
