use crate::theme;
use std::fs;
use std::path::PathBuf;

#[derive(Clone)]
pub struct AppConfig {
    pub dark_mode: bool,
    pub auto_backup_before_import: bool,
    pub last_theme_file: Option<PathBuf>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            dark_mode: false,
            auto_backup_before_import: true,
            last_theme_file: None,
        }
    }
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
                "auto_backup_before_import" => cfg.auto_backup_before_import = val != "false",
                "last_theme_file" => {
                    if val == "null" {
                        cfg.last_theme_file = None;
                    } else if let Some(inner) =
                        val.strip_prefix('"').and_then(|s| s.strip_suffix('"'))
                    {
                        let path = PathBuf::from(unescape_json(inner));
                        if path.is_file() {
                            cfg.last_theme_file = Some(path);
                        }
                    }
                }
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

        let file_json = match &self.last_theme_file {
            Some(p) => format!("\"{}\"", escape_json(&p.display().to_string())),
            None => "null".to_string(),
        };

        let body = format!(
            "{{\n  \"dark_mode\": {},\n  \"auto_backup_before_import\": {},\n  \"last_theme_file\": {}\n}}\n",
            self.dark_mode, self.auto_backup_before_import, file_json
        );

        let _ = fs::write(Self::config_path(), body);
    }
}

fn escape_json(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn unescape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('\\') => out.push('\\'),
                Some('"') => out.push('"'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}
