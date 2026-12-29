//! Export and import of profiles and macros as JSON files chosen by the user.
use std::io::Read;

const MAX: usize = 5_000_000;

/// Size limit and "is it JSON"; what is inside is the UI's business. Notepad's BOM is dropped.
fn check(text: &str) -> Result<&str, String> {
    if text.len() > MAX { return Err("too_big".into()); }
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    serde_json::from_str::<serde_json::Value>(text).map_err(|_| "bad_json")?;
    Ok(text)
}

fn dialog(win: &tauri::WebviewWindow) -> rfd::AsyncFileDialog {
    rfd::AsyncFileDialog::new().set_parent(win).add_filter("JSON", &["json"])
}

/// Saves `data` where the user says. false = cancelled.
#[tauri::command]
pub async fn export_json(data: String, name: String, win: tauri::WebviewWindow) -> Result<bool, String> {
    let data = check(&data)?;
    let Some(f) = dialog(&win).set_title("Exporter").set_file_name(name).save_file().await else { return Ok(false) };
    std::fs::write(f.path(), data).map_err(|e| e.to_string())?;
    Ok(true)
}

/// Content of the JSON file the user picks. None = cancelled.
#[tauri::command]
pub async fn import_json(win: tauri::WebviewWindow) -> Result<Option<String>, String> {
    let Some(f) = dialog(&win).set_title("Importer").pick_file().await else { return Ok(None) };
    let mut text = String::new();
    // Read one byte past the limit at most: a huge file is refused without being loaded.
    std::fs::File::open(f.path()).and_then(|f| f.take(MAX as u64 + 1).read_to_string(&mut text)).map_err(|e| e.to_string())?;
    check(&text).map(|t| Some(t.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_reasonable_json_passes() {
        assert_eq!(check("\u{feff}{\"a\":1}"), Ok("{\"a\":1}"));
        assert_eq!(check("{"), Err("bad_json".into()));
        assert_eq!(check(&" ".repeat(MAX + 1)), Err("too_big".into()));
    }
}
