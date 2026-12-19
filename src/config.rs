use crate::theme;
use std::fs;
use std::path::PathBuf;

#[derive(Clone, Default)]
pub struct AppConfig {
    pub dark_mode: bool,
    pub create_backup_on_import: bool,
}

impl AppConfig {
    pub fn config_path() -> PathBuf {
        theme::app_data_dir().join("config.json")
    }

    pub fn load() -> Self {
        let mut cfg = Self::default();
        let Ok(content) = fs::read_to_string(Self::config_path()) else {
            return cfg;
        };

        for line in content.lines() {
            let Some((raw_key, raw_val)) = line.split_once(':') else {
                continue;
            };
            let key = raw_key.trim().trim_matches('"');
            let val = raw_val.trim().trim_end_matches(',').trim();

            match key {
                "dark_mode" => cfg.dark_mode = val == "true",
                "create_backup_on_import" => cfg.create_backup_on_import = val == "true",
                _ => {}
            }
        }

        cfg
    }

    pub fn save(&self) {
        let dir = theme::app_data_dir();
        if fs::create_dir_all(&dir).is_err() {
            return;
        }

        let body = format!(
            "{{\n  \"dark_mode\": {},\n  \"create_backup_on_import\": {}\n}}\n",
            self.dark_mode, self.create_backup_on_import
        );
        let _ = fs::write(Self::config_path(), body);
    }
}
