use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Debug, Deserialize, Serialize, Clone)] // Added Clone derive
pub struct Config {
    pub activation_key: String,
    pub navigation_keys: NavigationKeys,
    pub click_keys: ClickKeys,
    pub display: DisplayConfig,
}

#[derive(Debug, Deserialize, Serialize, Clone)] // Added Clone derive
pub struct NavigationKeys {
    pub left: String,
    pub down: String,
    pub up: String,
    pub right: String,
}

#[derive(Debug, Deserialize, Serialize, Clone)] // Added Clone derive
pub struct ClickKeys {
    pub left_click: String,
    pub middle_click: String,
    pub right_click: String,
}

#[derive(Debug, Deserialize, Serialize, Clone)] // Added Clone derive
pub struct DisplayConfig {
    pub show_borders: bool,
    pub border_color: String,
    pub border_width: u32,
    pub highlight_color: String,
    pub background_alpha: u8,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            activation_key: "alt+m".to_string(),
            navigation_keys: NavigationKeys {
                left: "h".to_string(),
                down: "j".to_string(),
                up: "k".to_string(),
                right: "l".to_string(),
            },
            click_keys: ClickKeys {
                left_click: "a".to_string(),
                middle_click: "m".to_string(),
                right_click: "f".to_string(),
            },
            display: DisplayConfig {
                show_borders: true,
                border_color: "#FF0000".to_string(),
                border_width: 2,
                highlight_color: "#00FF00".to_string(),
                background_alpha: 64,
            },
        }
    }
}

impl Config {
    pub fn load() -> Result<Self, Box<dyn std::error::Error>> {
        let config_path = "config.toml";
        
        if std::path::Path::new(config_path).exists() {
            let config_str = fs::read_to_string(config_path)?;
            Ok(toml::from_str(&config_str)?)
        } else {
            let default_config = Config::default();
            let config_str = toml::to_string_pretty(&default_config)?;
            fs::write(config_path, config_str)?;
            println!("Created default config.toml");
            Ok(default_config)
        }
    }
}
