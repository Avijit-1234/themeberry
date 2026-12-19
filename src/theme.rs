use crate::shortcuts;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use winreg::RegKey;
use winreg::enums::HKEY_CURRENT_USER;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

const MAGIC: &[u8; 6] = b"TBRY01";
pub const THEME_EXT: &str = "tberry";
pub const UNDO_FILENAME: &str = "undo-to-last.tberry";

pub struct SyncReport {
    pub file_path: PathBuf,
    pub shortcuts_count: usize,
    pub undo_path: Option<PathBuf>,
}

pub struct ConsoleSnapshot {
    pub key_present: bool,
    pub face_name: String,
    pub font_height: u32,
    pub screen_colors: Option<u32>,
    pub window_alpha: Option<u32>,
    pub powershell_subkeys: usize,
    pub start_menu_shortcuts: usize,
}

fn silent_cmd(program: &str) -> Command {
    let mut cmd = Command::new(program);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd
}

pub fn app_data_dir() -> PathBuf {
    env::var_os("LOCALAPPDATA")
        .map(|base| PathBuf::from(base).join("Themeberry"))
        .unwrap_or_else(|| PathBuf::from("Themeberry"))
}

fn temp_reg_path(name: &str) -> PathBuf {
    env::temp_dir().join("Themeberry").join(name)
}

pub fn inspect_console_theme() -> ConsoleSnapshot {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let start_menu_shortcuts = shortcuts::powershell_shortcuts_dir()
        .map(|d| shortcuts::list_lnk_files(&d).len())
        .unwrap_or(0);

    let Ok(console_key) = hkcu.open_subkey("Console") else {
        return ConsoleSnapshot {
            key_present: false,
            face_name: "Default".to_string(),
            font_height: 0,
            screen_colors: None,
            window_alpha: None,
            powershell_subkeys: 0,
            start_menu_shortcuts,
        };
    };

    let face_name: String = console_key
        .get_value("FaceName")
        .ok()
        .filter(|s: &String| !s.trim().is_empty())
        .unwrap_or_else(|| "System Default".to_string());

    let font_size: u32 = console_key.get_value("FontSize").unwrap_or(0);
    let font_height = (font_size >> 16) & 0xFFFF;
    let screen_colors: Option<u32> = console_key.get_value("ScreenColors").ok();
    let window_alpha: Option<u32> = console_key.get_value("WindowAlpha").ok();

    let powershell_subkeys = console_key
        .enum_keys()
        .flatten()
        .filter(|k| k.to_ascii_lowercase().contains("powershell"))
        .count();

    ConsoleSnapshot {
        key_present: true,
        face_name,
        font_height,
        screen_colors,
        window_alpha,
        powershell_subkeys,
        start_menu_shortcuts,
    }
}

fn export_reg_bytes() -> Result<Vec<u8>, String> {
    let tmp = temp_reg_path("export.reg");
    if let Some(parent) = tmp.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Could not create temp folder: {e}"))?;
    }

    let out = silent_cmd("reg")
        .args(["export", r"HKCU\Console"])
        .arg(&tmp)
        .arg("/y")
        .output()
        .map_err(|e| format!("Failed to launch reg.exe: {e}"))?;

    if !out.status.success() {
        let _ = fs::remove_file(&tmp);
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
        let detail = if !stderr.is_empty() { stderr } else { stdout };
        return Err(if detail.is_empty() {
            "reg export failed with an unknown error.".to_string()
        } else {
            format!("reg export failed: {detail}")
        });
    }

    let bytes = fs::read(&tmp).map_err(|e| format!("Could not read exported registry data: {e}"));
    let _ = fs::remove_file(&tmp);
    bytes
}

fn validate_reg_bytes(bytes: &[u8]) -> Result<(), String> {
    if bytes.is_empty() {
        return Err("Registry data inside theme file is empty.".to_string());
    }

    let text = if bytes.starts_with(&[0xFF, 0xFE]) {
        let u16s: Vec<u16> = bytes[2..]
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        String::from_utf16_lossy(&u16s)
    } else {
        String::from_utf8_lossy(bytes).into_owned()
    };

    let first_line = text
        .trim_start_matches('\u{FEFF}')
        .lines()
        .next()
        .unwrap_or("")
        .trim();

    if first_line.starts_with("Windows Registry Editor Version") || first_line == "REGEDIT4" {
        Ok(())
    } else {
        Err("Invalid theme file: missing Windows Registry Editor header.".to_string())
    }
}

fn pack_bundle(reg_bytes: &[u8], shortcuts: &[(String, Vec<u8>)]) -> Vec<u8> {
    let mut buf = Vec::with_capacity(64 + reg_bytes.len());
    buf.extend_from_slice(MAGIC);
    buf.extend_from_slice(&(reg_bytes.len() as u32).to_le_bytes());
    buf.extend_from_slice(reg_bytes);
    buf.extend_from_slice(&(shortcuts.len() as u32).to_le_bytes());

    for (name, data) in shortcuts {
        let name_bytes = name.as_bytes();
        buf.extend_from_slice(&(name_bytes.len() as u32).to_le_bytes());
        buf.extend_from_slice(name_bytes);
        buf.extend_from_slice(&(data.len() as u32).to_le_bytes());
        buf.extend_from_slice(data);
    }

    buf
}

fn read_u32(data: &[u8], pos: &mut usize) -> Result<usize, String> {
    if *pos + 4 > data.len() {
        return Err("Corrupted .tberry file (unexpected end of file).".to_string());
    }
    let val = u32::from_le_bytes([data[*pos], data[*pos + 1], data[*pos + 2], data[*pos + 3]]);
    *pos += 4;
    Ok(val as usize)
}

fn read_slice<'a>(data: &'a [u8], pos: &mut usize, len: usize) -> Result<&'a [u8], String> {
    if *pos + len > data.len() {
        return Err("Corrupted .tberry file (truncated payload).".to_string());
    }
    let slice = &data[*pos..*pos + len];
    *pos += len;
    Ok(slice)
}

fn unpack_bundle(data: &[u8]) -> Result<(Vec<u8>, Vec<(String, Vec<u8>)>), String> {
    if data.len() < MAGIC.len() || &data[..MAGIC.len()] != MAGIC {
        return Err("Not a valid .tberry file.".to_string());
    }

    let mut pos = MAGIC.len();
    let reg_len = read_u32(data, &mut pos)?;
    let reg_bytes = read_slice(data, &mut pos, reg_len)?.to_vec();

    let count = read_u32(data, &mut pos)?;
    let mut shortcuts = Vec::with_capacity(count);
    for _ in 0..count {
        let name_len = read_u32(data, &mut pos)?;
        let name_bytes = read_slice(data, &mut pos, name_len)?;
        let name = String::from_utf8(name_bytes.to_vec())
            .map_err(|_| "Corrupted shortcut name inside .tberry file.".to_string())?;

        let data_len = read_u32(data, &mut pos)?;
        let lnk_bytes = read_slice(data, &mut pos, data_len)?.to_vec();
        shortcuts.push((name, lnk_bytes));
    }

    Ok((reg_bytes, shortcuts))
}

pub fn export_theme_file(dest_file: &Path) -> Result<SyncReport, String> {
    if let Some(parent) = dest_file.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Could not access target folder: {e}"))?;
        }
    }

    let reg_bytes = export_reg_bytes()?;
    let shortcuts = shortcuts::collect_shortcuts()?;
    let bundle = pack_bundle(&reg_bytes, &shortcuts);

    fs::write(dest_file, bundle)
        .map_err(|e| format!("Could not write {}: {e}", dest_file.display()))?;

    Ok(SyncReport {
        file_path: dest_file.to_path_buf(),
        shortcuts_count: shortcuts.len(),
        undo_path: None,
    })
}

pub fn import_theme_file(src_file: &Path, create_backup: bool) -> Result<SyncReport, String> {
    if !src_file.exists() {
        return Err(format!("Theme file not found: {}", src_file.display()));
    }

    // Read and validate the incoming theme BEFORE writing undo-to-last.tberry
    // so re-importing undo-to-last.tberry itself works safely.
    let raw = fs::read(src_file)
        .map_err(|e| format!("Could not read {}: {e}", src_file.display()))?;
    let (reg_bytes, shortcuts) = unpack_bundle(&raw)?;
    validate_reg_bytes(&reg_bytes)?;

    let undo_path = if create_backup {
        let target_dir = src_file.parent().unwrap_or_else(|| Path::new("."));
        let path = target_dir.join(UNDO_FILENAME);
        export_theme_file(&path)?;
        Some(path)
    } else {
        None
    };

    let tmp = temp_reg_path("import.reg");
    if let Some(parent) = tmp.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Could not create temp folder: {e}"))?;
    }
    fs::write(&tmp, &reg_bytes)
        .map_err(|e| format!("Could not write temporary registry file: {e}"))?;

    let out = silent_cmd("reg")
        .args(["import"])
        .arg(&tmp)
        .output();

    let _ = fs::remove_file(&tmp);

    let out = out.map_err(|e| format!("Failed to launch reg.exe: {e}"))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
        let detail = if !stderr.is_empty() { stderr } else { stdout };
        return Err(if detail.is_empty() {
            "reg import failed with an unknown error.".to_string()
        } else {
            format!("reg import failed: {detail}")
        });
    }

    let shortcuts_count = shortcuts::restore_shortcut_bytes(&shortcuts)?;

    Ok(SyncReport {
        file_path: src_file.to_path_buf(),
        shortcuts_count,
        undo_path,
    })
}

pub fn open_folder(dir: &Path) {
    let _ = Command::new("explorer").arg(dir).spawn();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_tberry_bundle() {
        let reg = b"Windows Registry Editor Version 5.00\r\n[HKEY_CURRENT_USER\\Console]\r\n";
        let lnks = vec![
            ("Windows PowerShell.lnk".to_string(), vec![1, 2, 3, 4]),
            ("Windows PowerShell (x86).lnk".to_string(), vec![9, 8, 7]),
        ];

        let packed = pack_bundle(reg, &lnks);
        let (unpacked_reg, unpacked_lnks) = unpack_bundle(&packed).unwrap();

        assert_eq!(unpacked_reg, reg);
        assert_eq!(unpacked_lnks, lnks);
        assert!(validate_reg_bytes(&unpacked_reg).is_ok());
    }

    #[test]
    fn rejects_invalid_bundle() {
        assert!(unpack_bundle(b"not a tberry file").is_err());
    }
}
