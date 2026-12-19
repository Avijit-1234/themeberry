use std::env;
use std::fs;
use std::path::{Path, PathBuf};

pub fn powershell_shortcuts_dir() -> Option<PathBuf> {
    env::var_os("APPDATA").map(|base| {
        PathBuf::from(base)
            .join("Microsoft")
            .join("Windows")
            .join("Start Menu")
            .join("Programs")
            .join("Windows PowerShell")
    })
}

pub fn list_lnk_files(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };

    entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.is_file()
                && p.extension()
                    .and_then(|ext| ext.to_str())
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("lnk"))
        })
        .collect()
}

pub fn collect_shortcuts() -> Result<Vec<(String, Vec<u8>)>, String> {
    let Some(src_dir) = powershell_shortcuts_dir() else {
        return Ok(Vec::new());
    };
    if !src_dir.exists() {
        return Ok(Vec::new());
    }

    let mut items = Vec::new();
    for lnk in list_lnk_files(&src_dir) {
        if let Some(name) = lnk.file_name().and_then(|n| n.to_str()) {
            let bytes = fs::read(&lnk)
                .map_err(|e| format!("Failed to read shortcut {name}: {e}"))?;
            items.push((name.to_string(), bytes));
        }
    }
    Ok(items)
}

pub fn restore_shortcut_bytes(items: &[(String, Vec<u8>)]) -> Result<usize, String> {
    if items.is_empty() {
        return Ok(0);
    }

    let dest_dir = powershell_shortcuts_dir()
        .ok_or_else(|| "Could not resolve %APPDATA% for Start Menu shortcuts.".to_string())?;

    fs::create_dir_all(&dest_dir)
        .map_err(|e| format!("Could not access Start Menu PowerShell folder: {e}"))?;

    let mut restored = 0usize;
    for (name, bytes) in items {
        let safe_name = Path::new(name)
            .file_name()
            .ok_or_else(|| format!("Invalid shortcut name in theme file: {name}"))?;
        fs::write(dest_dir.join(safe_name), bytes)
            .map_err(|e| format!("Failed to restore shortcut {name}: {e}"))?;
        restored += 1;
    }

    Ok(restored)
}
