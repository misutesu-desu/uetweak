use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::{ini, vdf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Store {
    Steam,
    Epic,
    Manual,
}

#[derive(Debug, Clone)]
pub struct Game {
    pub name: String,
    pub store: Store,
    pub install_dir: PathBuf,
    /// Name the engine uses for the Saved folder, taken from the shipping exe.
    pub project: String,
    pub exe: PathBuf,
}

const SHIPPING_SUFFIXES: [&str; 2] = ["-Win64-Shipping.exe", "-WinGDK-Shipping.exe"];
const PLATFORM_DIRS: [&str; 3] = ["Windows", "WindowsNoEditor", "WinGDK"];

/// Finds `<Project>/Binaries/Win64/<Project>-Win64-Shipping.exe` up to two folders deep.
pub fn find_unreal(install_dir: &Path) -> Option<(String, PathBuf)> {
    let mut dirs = vec![install_dir.to_path_buf()];
    for depth in 0..3 {
        let mut next = Vec::new();
        for dir in &dirs {
            if let Some(found) = shipping_exe_in(dir) {
                return Some(found);
            }
            if depth < 2 {
                let Ok(entries) = fs::read_dir(dir) else { continue };
                for entry in entries.flatten() {
                    let name = entry.file_name();
                    let skip = name.eq_ignore_ascii_case("Engine") || name.to_string_lossy().starts_with('.');
                    if entry.file_type().is_ok_and(|t| t.is_dir()) && !skip {
                        next.push(entry.path());
                    }
                }
            }
        }
        dirs = next;
    }
    None
}

fn shipping_exe_in(project_dir: &Path) -> Option<(String, PathBuf)> {
    if !project_dir.join("Content").join("Paks").is_dir() {
        return None;
    }
    for platform in ["Win64", "WinGDK"] {
        let Ok(entries) = fs::read_dir(project_dir.join("Binaries").join(platform)) else { continue };
        for entry in entries.flatten() {
            let file = entry.file_name().to_string_lossy().into_owned();
            for suffix in SHIPPING_SUFFIXES {
                if let Some(project) = file.strip_suffix(suffix) {
                    return Some((project.to_owned(), entry.path()));
                }
            }
        }
    }
    None
}

pub fn steam_libraries() -> Vec<PathBuf> {
    let Some(steam) = steam_root() else { return Vec::new() };
    let mut libs = vec![steam.clone()];
    let vdf_path = steam.join("steamapps").join("libraryfolders.vdf");
    if let Ok(text) = fs::read_to_string(vdf_path) {
        if let Ok(root) = vdf::parse(&text) {
            if let Some(folders) = root.get("libraryfolders") {
                for (_, lib) in folders.children() {
                    if let Some(p) = lib.str("path") {
                        let p = PathBuf::from(p);
                        if !libs.iter().any(|l| same_path(l, &p)) {
                            libs.push(p);
                        }
                    }
                }
            }
        }
    }
    libs
}

fn same_path(a: &Path, b: &Path) -> bool {
    let norm = |p: &Path| p.to_string_lossy().replace('/', "\\").trim_end_matches('\\').to_lowercase();
    norm(a) == norm(b)
}

fn steam_root() -> Option<PathBuf> {
    use winreg::RegKey;
    use winreg::enums::HKEY_CURRENT_USER;
    let key = RegKey::predef(HKEY_CURRENT_USER).open_subkey(r"Software\Valve\Steam").ok()?;
    let path: String = key.get_value("SteamPath").ok()?;
    Some(PathBuf::from(path.replace('/', "\\")))
}

pub fn steam_games(library: &Path) -> Vec<Game> {
    let apps = library.join("steamapps");
    let Ok(entries) = fs::read_dir(&apps) else { return Vec::new() };
    let mut games = Vec::new();
    for entry in entries.flatten() {
        let file = entry.file_name().to_string_lossy().into_owned();
        if !(file.starts_with("appmanifest_") && file.ends_with(".acf")) {
            continue;
        }
        let Ok(text) = fs::read_to_string(entry.path()) else { continue };
        let Ok(root) = vdf::parse(&text) else { continue };
        let Some(state) = root.get("AppState") else { continue };
        let (Some(name), Some(dir)) = (state.str("name"), state.str("installdir")) else { continue };
        let install_dir = apps.join("common").join(dir);
        if let Some((project, exe)) = find_unreal(&install_dir) {
            games.push(Game { name: name.to_owned(), store: Store::Steam, install_dir, project, exe });
        }
    }
    games
}

pub fn epic_games() -> Vec<Game> {
    let dir = Path::new(r"C:\ProgramData\Epic\EpicGamesLauncher\Data\Manifests");
    let Ok(entries) = fs::read_dir(dir) else { return Vec::new() };
    let mut games = Vec::new();
    for entry in entries.flatten() {
        if entry.path().extension().is_none_or(|e| e != "item") {
            continue;
        }
        let Ok(text) = fs::read_to_string(entry.path()) else { continue };
        let Ok(json) = serde_json::from_str::<serde_json::Value>(&text) else { continue };
        let (Some(name), Some(loc)) = (json["DisplayName"].as_str(), json["InstallLocation"].as_str()) else {
            continue;
        };
        let install_dir = PathBuf::from(loc);
        if let Some((project, exe)) = find_unreal(&install_dir) {
            games.push(Game { name: name.to_owned(), store: Store::Epic, install_dir, project, exe });
        }
    }
    games
}

pub fn manual_game(install_dir: &Path) -> Option<Game> {
    let (project, exe) = find_unreal(install_dir)?;
    let name = install_dir.file_name()?.to_string_lossy().into_owned();
    Some(Game { name, store: Store::Manual, install_dir: install_dir.to_path_buf(), project, exe })
}

pub fn scan_all() -> Vec<Game> {
    let mut games: Vec<Game> = steam_libraries().iter().flat_map(|l| steam_games(l)).collect();
    games.extend(epic_games());
    games.sort_by_key(|g| g.name.to_lowercase());
    games.dedup_by(|a, b| same_path(&a.install_dir, &b.install_dir));
    games
}

/// Folders a game may use for its user config, most common first.
pub fn config_candidates(game: &Game) -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if let Some(local) = dirs::data_local_dir() {
        roots.push(local.join(&game.project));
    }
    if let Some(docs) = dirs::document_dir() {
        roots.push(docs.join("My Games").join(&game.project));
    }
    if let Some(project_dir) = game.exe.parent().and_then(Path::parent).and_then(Path::parent) {
        roots.push(project_dir.to_path_buf());
    }
    roots
        .into_iter()
        .flat_map(|r| PLATFORM_DIRS.map(|p| r.join("Saved").join("Config").join(p)))
        .collect()
}

/// The config folder the game actually created. None until the game has run once.
pub fn config_dir(game: &Game) -> Option<PathBuf> {
    let candidates = config_candidates(game);
    candidates
        .iter()
        .find(|d| d.join("GameUserSettings.ini").is_file())
        .or_else(|| candidates.iter().find(|d| d.is_dir()))
        .cloned()
}

pub fn read_engine_ini(config_dir: &Path) -> io::Result<String> {
    match fs::read(config_dir.join("Engine.ini")) {
        Ok(bytes) => Ok(String::from_utf8_lossy(&bytes).into_owned()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(String::new()),
        Err(e) => Err(e),
    }
}

pub const BACKUP_NAME: &str = "Engine.ini.uetweak-backup";

/// Writes our block. The first write keeps a copy of the untouched file next to it.
pub fn write_engine_ini(config_dir: &Path, cvars: &[(String, String)]) -> io::Result<()> {
    let path = config_dir.join("Engine.ini");
    let current = read_engine_ini(config_dir)?;
    let backup = config_dir.join(BACKUP_NAME);
    if path.is_file() && !backup.exists() && ini::applied(&current).is_empty() {
        fs::copy(&path, &backup)?;
    }
    let updated = ini::apply(&current, cvars);
    if ini::is_blank(&updated) {
        return match fs::remove_file(&path) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        };
    }
    set_readonly(&path, false)?;
    let tmp = config_dir.join("Engine.ini.uetweak-tmp");
    fs::write(&tmp, updated)?;
    fs::rename(&tmp, &path)
}

fn set_readonly(path: &Path, readonly: bool) -> io::Result<()> {
    match fs::metadata(path) {
        Ok(meta) => {
            let mut perms = meta.permissions();
            if perms.readonly() != readonly {
                #[allow(clippy::permissions_set_readonly_false)]
                perms.set_readonly(readonly);
                fs::set_permissions(path, perms)?;
            }
            Ok(())
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fake_game(root: &Path, project: &str) -> PathBuf {
        let p = root.join(project);
        fs::create_dir_all(p.join("Content").join("Paks")).unwrap();
        fs::create_dir_all(p.join("Binaries").join("Win64")).unwrap();
        fs::create_dir_all(root.join("Engine").join("Binaries")).unwrap();
        let exe = p.join("Binaries").join("Win64").join(format!("{project}-Win64-Shipping.exe"));
        fs::write(&exe, b"").unwrap();
        exe
    }

    #[test]
    fn finds_project_from_shipping_exe() {
        let tmp = tempfile::tempdir().unwrap();
        let exe = fake_game(tmp.path(), "MyGame");
        let (project, found) = find_unreal(tmp.path()).unwrap();
        assert_eq!(project, "MyGame");
        assert_eq!(found, exe);
    }

    #[test]
    fn ignores_folder_without_paks() {
        let tmp = tempfile::tempdir().unwrap();
        fs::create_dir_all(tmp.path().join("X").join("Binaries").join("Win64")).unwrap();
        fs::write(tmp.path().join("X/Binaries/Win64/X-Win64-Shipping.exe"), b"").unwrap();
        assert!(find_unreal(tmp.path()).is_none());
    }

    #[test]
    fn write_backs_up_once_and_revert_restores() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        let original = "[Core.System]\r\nx=1\r\n";
        fs::write(dir.join("Engine.ini"), original).unwrap();

        let cv = vec![("r.FilmGrain".to_string(), "0".to_string())];
        write_engine_ini(dir, &cv).unwrap();
        write_engine_ini(dir, &cv).unwrap();
        assert_eq!(fs::read_to_string(dir.join(BACKUP_NAME)).unwrap(), original);
        assert_eq!(ini::applied(&read_engine_ini(dir).unwrap()), cv);

        write_engine_ini(dir, &[]).unwrap();
        assert_eq!(fs::read_to_string(dir.join("Engine.ini")).unwrap(), original);
    }

    #[test]
    fn revert_deletes_file_we_created() {
        let tmp = tempfile::tempdir().unwrap();
        let cv = vec![("r.FilmGrain".to_string(), "0".to_string())];
        write_engine_ini(tmp.path(), &cv).unwrap();
        assert!(!tmp.path().join(BACKUP_NAME).exists());
        write_engine_ini(tmp.path(), &[]).unwrap();
        assert!(!tmp.path().join("Engine.ini").exists());
    }
}
