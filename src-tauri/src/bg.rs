//! Background images: copies kept in `<storage folder>/backgrounds`, named by content. The UI only ever handles those
//! names: it never gives us a path to read or delete.

use base64::{Engine, engine::general_purpose::STANDARD};
use std::{io::Read, path::Path};
use tauri::{AppHandle, WebviewWindow};

const MAX: usize = 3_000_000;
const DIR: &str = "backgrounds";
const EXT: [&str; 4] = ["png", "jpg", "gif", "webp"];

/// Extension from the content itself, not from the file name.
fn kind(b: &[u8]) -> Option<&'static str> {
    match b {
        [0x89, b'P', b'N', b'G', ..] => Some("png"),
        [0xFF, 0xD8, 0xFF, ..] => Some("jpg"),
        [b'G', b'I', b'F', b'8', ..] => Some("gif"),
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => Some("webp"),
        _ => None,
    }
}

/// Exactly what `save` produces: 16 hex digits and a known extension. No separator, so no way out of the folder.
fn valid(name: &str) -> bool {
    name.split_once('.').is_some_and(|(id, ext)| id.len() == 16 && id.bytes().all(|c| matches!(c, b'0'..=b'9' | b'a'..=b'f')) && EXT.contains(&ext))
}

fn save(store: &Path, bytes: &[u8]) -> Result<String, String> {
    if bytes.len() > MAX { return Err("too_big".into()); }
    let ext = kind(bytes).ok_or("bad_type")?;
    let mut hash = std::hash::DefaultHasher::new();
    std::hash::Hash::hash(bytes, &mut hash);
    let name = format!("{:016x}.{ext}", std::hash::Hasher::finish(&hash));
    let dir = store.join(DIR);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let tmp = dir.join(format!("{name}.tmp"));
    std::fs::write(&tmp, bytes).and_then(|_| std::fs::rename(&tmp, dir.join(&name))).map_err(|e| e.to_string())?;
    Ok(name)
}

/// The data URL that older versions kept in the preferences.
fn import(store: &Path, url: &str) -> Result<String, String> {
    let (head, body) = url.split_once(',').ok_or("bad_type")?;
    if !head.starts_with("data:image/") || body.len() > MAX / 3 * 4 + 4 { return Err("bad_type".into()); }
    save(store, &STANDARD.decode(body).map_err(|_| "bad_type")?)
}

/// The storage folder changed: the images the preferences refer to go along.
pub fn copy_all(old: &Path, new: &Path) -> std::io::Result<()> {
    let Ok(files) = std::fs::read_dir(old.join(DIR)) else { return Ok(()) };
    std::fs::create_dir_all(new.join(DIR))?;
    for f in files {
        let f = f?;
        let to = new.join(DIR).join(f.file_name());
        if f.file_name().to_str().is_some_and(valid) && !to.exists() { std::fs::copy(f.path(), to)?; }
    }
    Ok(())
}

/// Copies the image the user picks. Its name, or None if cancelled.
#[tauri::command]
pub async fn pick_image(win: WebviewWindow, app: AppHandle) -> Result<Option<String>, String> {
    let Some(f) = rfd::AsyncFileDialog::new().set_parent(&win).set_title("Choisir une image")
        .add_filter("Images", &["png", "jpg", "jpeg", "webp", "gif"]).pick_file().await else { return Ok(None) };
    let mut bytes = Vec::new();
    // One byte past the limit at most: a huge file is refused without being loaded.
    std::fs::File::open(f.path()).and_then(|f| f.take(MAX as u64 + 1).read_to_end(&mut bytes)).map_err(|e| e.to_string())?;
    save(&crate::store_dir(&app)?, &bytes).map(Some)
}

#[tauri::command]
pub fn bg_import(data: String, app: AppHandle) -> Result<String, String> {
    import(&crate::store_dir(&app)?, &data)
}

#[tauri::command]
pub async fn bg_read(name: String, app: AppHandle) -> Result<tauri::ipc::Response, String> {
    if !valid(&name) { return Err("bad_name".into()); }
    let bytes = std::fs::read(crate::store_dir(&app)?.join(DIR).join(name)).map_err(|e| e.to_string())?;
    Ok(tauri::ipc::Response::new(bytes))
}

#[tauri::command]
pub fn bg_remove(name: String, app: AppHandle) -> Result<(), String> {
    if !valid(&name) { return Err("bad_name".into()); }
    std::fs::remove_file(crate::store_dir(&app)?.join(DIR).join(name)).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_migration_and_folder_move() {
        for bad in ["", "..", "../0123456789abcdef.png", "0123456789abcde.png", "0123456789ABCDEF.png", "0123456789abcdef.exe", "0123456789abcdef.png/..", "..\\23456789abcdef.png", "C:\\a.png"] {
            assert!(!valid(bad), "{bad}");
        }
        let root = std::env::temp_dir().join(format!("bg-test-{}", std::process::id()));
        let png = [0x89, b'P', b'N', b'G', 13, 10, 26, 10];
        let name = import(&root, &format!("data:image/png;base64,{}", STANDARD.encode(png))).unwrap();
        assert!(valid(&name) && name.ends_with(".png"));
        assert_eq!(std::fs::read(root.join(DIR).join(&name)).unwrap(), png);
        assert!(import(&root, "data:image/png;base64,QUJD").is_err()); // "ABC" is not an image
        assert!(import(&root, "data:text/html;base64,QUJD").is_err());
        assert_eq!(save(&root, &vec![0xFF; MAX + 1]), Err("too_big".into()));
        copy_all(&root, &root.join("moved")).unwrap();
        assert!(root.join("moved").join(DIR).join(&name).exists());
        std::fs::remove_dir_all(&root).unwrap();
    }
}
