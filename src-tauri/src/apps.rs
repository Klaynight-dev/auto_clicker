//! Installed programs, read from the Start Menu shortcuts (all users + current user).
//! Store apps without a shortcut are not listed: the file picker still reaches everything else.
use std::path::Path;

/// Uninstallers, readmes and the like are noise in a "pick an app" list.
fn keep(name: &str) -> bool {
    let n = name.to_lowercase();
    !["uninstall", "désinstall", "desinstal", "deinstall", "readme", "léez-moi", "help", "aide", "license", "licence"].iter().any(|w| n.contains(w))
}

fn walk(dir: &Path, out: &mut Vec<(String, String)>, depth: u8) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let p = e.path();
        if p.is_dir() {
            if depth < 4 { walk(&p, out, depth + 1); }
        } else if p.extension().is_some_and(|x| x.eq_ignore_ascii_case("lnk")) {
            let name = p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
            if keep(&name) { out.push((name, p.to_string_lossy().into_owned())); }
        }
    }
}

/// (name, path to the .lnk) sorted by name, one entry per name. `explorer <path>` launches it.
pub fn installed() -> Vec<(String, String)> {
    let mut out = Vec::new();
    for var in ["ProgramData", "APPDATA"] {
        if let Some(base) = std::env::var_os(var) {
            walk(&Path::new(&base).join(r"Microsoft\Windows\Start Menu\Programs"), &mut out, 0);
        }
    }
    out.sort_by_key(|(n, _)| n.to_lowercase());
    out.dedup_by(|a, b| a.0.eq_ignore_ascii_case(&b.0));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noise_is_filtered_and_apps_are_kept() {
        assert!(keep("Discord") && keep("Visual Studio Code"));
        assert!(!keep("Uninstall Discord") && !keep("Désinstaller Foo") && !keep("Readme"));
    }
}
