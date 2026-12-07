use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

const CONFIG_FILE: &str = "ssak_config.json";

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct AppConfig {
    pub input_dir: String,
    pub output_dir: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        AppConfig {
            input_dir: ".".to_string(),
            output_dir: "./output".to_string(),
        }
    }
}

/// Постоянная папка настроек пользователя (Windows: %APPDATA%\ssak).
#[cfg(target_os = "windows")]
fn config_dir() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|p| PathBuf::from(p).join("ssak"))
}

/// Постоянная папка настроек пользователя (macOS: ~/Library/Application Support/ssak).
#[cfg(target_os = "macos")]
fn config_dir() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|h| {
        PathBuf::from(h)
            .join("Library")
            .join("Application Support")
            .join("ssak")
    })
}

/// Постоянная папка настроек пользователя (Linux: $XDG_CONFIG_HOME/ssak или ~/.config/ssak).
#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn config_dir() -> Option<PathBuf> {
    if let Some(x) = std::env::var_os("XDG_CONFIG_HOME") {
        if !x.is_empty() {
            return Some(PathBuf::from(x).join("ssak"));
        }
    }
    std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config").join("ssak"))
}

/// Основной путь к файлу настроек. Если папку пользователя определить нельзя — текущая папка.
fn config_path() -> PathBuf {
    config_dir()
        .map(|d| d.join(CONFIG_FILE))
        .unwrap_or_else(|| PathBuf::from(CONFIG_FILE))
}

/// Все места, где искать файл настроек, по порядку приоритета:
/// папка пользователя, папка рядом с программой, текущая папка (старое поведение).
fn candidate_paths() -> Vec<PathBuf> {
    let mut paths = vec![config_path()];
    if let Some(exe_side) = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join(CONFIG_FILE)))
    {
        paths.push(exe_side);
    }
    paths.push(PathBuf::from(CONFIG_FILE));
    paths.dedup();
    paths
}

impl AppConfig {
    pub fn load() -> Self {
        for path in candidate_paths() {
            if !path.exists() {
                continue;
            }
            match fs::read_to_string(&path) {
                Ok(content) => match serde_json::from_str::<AppConfig>(&content) {
                    Ok(cfg) => return cfg,
                    Err(e) => println!(
                        "Предупреждение: не удалось разобрать файл настроек {}: {}",
                        path.display(),
                        e
                    ),
                },
                Err(e) => println!(
                    "Предупреждение: не удалось прочитать файл настроек {}: {}",
                    path.display(),
                    e
                ),
            }
        }
        AppConfig::default()
    }

    /// Сохраняет настройки в постоянную папку пользователя и возвращает путь к файлу.
    pub fn save(&self) -> std::io::Result<PathBuf> {
        let path = config_path();
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }
        let content = serde_json::to_string_pretty(self)?;
        fs::write(&path, content)?;
        Ok(path)
    }

    #[allow(dead_code)]
    pub fn input_path(&self, filename: &str) -> PathBuf {
        Path::new(&self.input_dir).join(filename)
    }

    pub fn output_path(&self, filename: &str) -> PathBuf {
        Path::new(&self.output_dir).join(filename)
    }

    pub fn ensure_output_dir(&self) -> std::io::Result<()> {
        fs::create_dir_all(&self.output_dir)
    }
}

pub fn configure_paths(config: &mut AppConfig) {
    println!("Текущая папка с исходными данными: {}", config.input_dir);
    println!("Текущая папка для результатов: {}", config.output_dir);
    println!("Файл настроек: {}", config_path().display());
    println!();

    let input: String = dialoguer::Input::new()
        .with_prompt("Введите новую папку с исходными данными (Enter — оставить без изменений)")
        .default(config.input_dir.clone())
        .interact_text()
        .unwrap_or_else(|_| config.input_dir.clone());

    let output: String = dialoguer::Input::new()
        .with_prompt("Введите новую папку для результатов (Enter — оставить без изменений)")
        .default(config.output_dir.clone())
        .interact_text()
        .unwrap_or_else(|_| config.output_dir.clone());

    config.input_dir = input;
    config.output_dir = output;

    if let Err(e) = config.ensure_output_dir() {
        println!("Не удалось создать папку для результатов: {}", e);
    }

    match config.save() {
        Ok(path) => println!("Настройки сохранены в {}", path.display()),
        Err(e) => println!(
            "Ошибка сохранения настроек ({}): {}",
            config_path().display(),
            e
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_values() {
        let cfg = AppConfig::default();
        assert_eq!(cfg.input_dir, ".");
        assert_eq!(cfg.output_dir, "./output");
    }

    #[test]
    fn config_json_roundtrip() {
        let cfg = AppConfig {
            input_dir: "/data/in".to_string(),
            output_dir: "/data/out".to_string(),
        };
        let json = serde_json::to_string_pretty(&cfg).unwrap();
        let back: AppConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(back.input_dir, cfg.input_dir);
        assert_eq!(back.output_dir, cfg.output_dir);
    }

    #[test]
    fn config_path_ends_with_config_file_name() {
        assert!(config_path().ends_with(CONFIG_FILE));
    }

    #[test]
    fn candidate_paths_start_with_primary_path() {
        let paths = candidate_paths();
        assert_eq!(paths[0], config_path());
        assert!(paths.len() >= 2);
    }
}
