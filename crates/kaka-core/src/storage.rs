//! JSON persistence in `$XDG_DATA_HOME/io.github.spaghetticodez.kaka/`.
//!
//! Data lives in the data dir (not the cache dir, which cleaners wipe), writes
//! are atomic, corrupt files are moved aside instead of being overwritten, and a
//! LaLa library/config is imported once on first start.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::UNIX_EPOCH;

use rustix::fs::{CWD, RenameFlags, renameat_with};
use serde_json::Value;
use tempfile::NamedTempFile;

use crate::model::{AppConfig, TrainerEntry, library_from_json, library_to_json};

pub const APP_ID: &str = "io.github.spaghetticodez.kaka";
pub const LIBRARY_FILE_NAME: &str = "library.json";
pub const CONFIG_FILE_NAME: &str = "config.json";

/// `$<var>` when set and non-empty, else `$HOME/<fallback>` (XDG base directory rules).
pub fn xdg_dir(var: &str, fallback: &str) -> PathBuf {
    match std::env::var_os(var) {
        Some(v) if !v.is_empty() => PathBuf::from(v),
        _ => home_dir().join(fallback),
    }
}

pub fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default()
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Access {
    #[default]
    Unread,
    Writable,
    Blocked,
}

/// Files for which loading failed and saving would risk data loss.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Protection {
    pub library: bool,
    pub config: bool,
}

/// Root-to-row labels and types, never IDs, live values or switch states.
pub type Favourite = Vec<(crate::ce_state::RecordKind, String)>;
pub type Favourites = std::collections::BTreeSet<Favourite>;

pub struct LocalStorage {
    data_dir: PathBuf,
    legacy_dir: PathBuf,
    library: Mutex<Access>,
    config: Mutex<Access>,
}

impl LocalStorage {
    pub fn new(data_dir: impl Into<PathBuf>, legacy_dir: impl Into<PathBuf>) -> Self {
        Self {
            data_dir: data_dir.into(),
            legacy_dir: legacy_dir.into(),
            library: Mutex::default(),
            config: Mutex::default(),
        }
    }

    /// The user's real locations: the KaKa data dir, and LaLa's old cache dir for the import.
    pub fn from_env() -> Self {
        Self::new(
            xdg_dir("XDG_DATA_HOME", ".local/share").join(APP_ID),
            xdg_dir("XDG_CACHE_HOME", ".cache")
                .join("com.aironheart.lala")
                .join("config"),
        )
    }

    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    fn dir(&self) -> io::Result<&Path> {
        fs::create_dir_all(&self.data_dir)?;
        Ok(&self.data_dir)
    }

    pub fn protection(&self) -> Protection {
        let blocked = |access: &Mutex<Access>| {
            *access.lock().unwrap_or_else(|p| p.into_inner()) == Access::Blocked
        };
        Protection {
            library: blocked(&self.library),
            config: blocked(&self.config),
        }
    }

    pub fn read_library(&self) -> Vec<TrainerEntry> {
        let (entries, imported) = self.load(&self.library, LIBRARY_FILE_NAME, library_from_json);
        if imported
            && !entries.is_empty()
            && let Err(e) = self.write_library(&entries)
        {
            eprintln!("Could not save the imported LaLa library: {e}");
        }
        entries
    }

    pub fn write_library(&self, entries: &[TrainerEntry]) -> io::Result<()> {
        self.atomic_write(&self.library, LIBRARY_FILE_NAME, &library_to_json(entries))
    }

    pub fn read_config(&self) -> AppConfig {
        self.load(&self.config, CONFIG_FILE_NAME, AppConfig::from_json)
            .0
    }

    pub fn write_config(&self, config: &AppConfig) -> io::Result<()> {
        self.atomic_write(&self.config, CONFIG_FILE_NAME, &config.to_json())
    }

    /// Only confirmed absence permits legacy import. A read or quarantine error
    /// keeps the original in place and blocks this file's saves, including quit.
    fn load<T: Default>(
        &self,
        access: &Mutex<Access>,
        name: &str,
        parse: impl Fn(&Value) -> Option<T>,
    ) -> (T, bool) {
        let mut access = access.lock().unwrap_or_else(|p| p.into_inner());
        *access = Access::Blocked;
        let result = self.dir().and_then(|dir| {
            let file = dir.join(name);
            match fs::symlink_metadata(&file) {
                Ok(_) => read_json(&file, parse, true).map(|value| (value, false)),
                Err(e) if e.kind() == io::ErrorKind::NotFound => {
                    let legacy = self.legacy_dir.join(name);
                    if legacy.try_exists()? {
                        read_json(&legacy, parse, false).map(|value| (value, true))
                    } else {
                        Ok((T::default(), false))
                    }
                }
                Err(e) => Err(e),
            }
        });
        match result {
            Ok(value) => {
                *access = Access::Writable;
                value
            }
            Err(e) => {
                eprintln!("Could not load {name}; saving disabled: {e}");
                (T::default(), false)
            }
        }
    }

    fn atomic_write(&self, access: &Mutex<Access>, name: &str, content: &str) -> io::Result<()> {
        let guard = access.lock().unwrap_or_else(|p| p.into_inner());
        match *guard {
            Access::Unread => return Ok(()),
            Access::Blocked => {
                return Err(io::Error::other(format!(
                    "{name}: load failed; saving disabled"
                )));
            }
            Access::Writable => {}
        }
        self.replace_file(name, content)
    }

    /// One read/modify/write across all open panels. Only a genuinely absent
    /// sidecar starts empty; never replace unreadable, malformed or linked data.
    pub fn favourites(
        &self,
        table: &str,
        change: Option<(Favourite, bool)>,
    ) -> io::Result<Favourites> {
        static LOCK: Mutex<()> = Mutex::new(());
        let _guard = LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let name = "favourites.json";
        let path = self.data_dir.join(name);
        let mut tables: std::collections::BTreeMap<String, Favourites> =
            match fs::symlink_metadata(&path) {
                Ok(m) if m.is_file() => serde_json::from_slice(&fs::read(path)?)?,
                Ok(_) => return Err(io::Error::other("expected a regular favourites file")),
                Err(e) if e.kind() == io::ErrorKind::NotFound => Default::default(),
                Err(e) => return Err(e),
            };
        if let Some((key, starred)) = change {
            let set = tables.entry(table.to_owned()).or_default();
            if starred {
                set.insert(key);
            } else {
                set.remove(&key);
                if set.is_empty() {
                    tables.remove(table);
                }
            }
            self.replace_file(name, &serde_json::to_string_pretty(&tables)?)?;
        }
        Ok(tables.remove(table).unwrap_or_default())
    }

    fn replace_file(&self, name: &str, content: &str) -> io::Result<()> {
        let dir = self.dir()?;
        let mut tmp = NamedTempFile::new_in(dir)?;
        tmp.write_all(content.as_bytes())?;
        tmp.as_file().sync_all()?;
        tmp.persist(dir.join(name))?;
        Ok(())
    }
}

/// Only malformed content is quarantined, never a filesystem error or a legacy file.
fn read_json<T: Default>(
    file: &Path,
    parse: impl Fn(&Value) -> Option<T>,
    own: bool,
) -> io::Result<T> {
    let bytes = fs::read(file)?;
    if let Some(value) = serde_json::from_slice(&bytes)
        .ok()
        .and_then(|json| parse(&json))
    {
        return Ok(value);
    }
    if own {
        let modified = fs::metadata(file)?.modified()?;
        let millis = modified
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        let mut aside = file.as_os_str().to_owned();
        aside.push(format!(".corrupt-{millis}"));
        renameat_with(CWD, file, CWD, Path::new(&aside), RenameFlags::NOREPLACE)?;
        eprintln!("Moved corrupt file to {}", Path::new(&aside).display());
    }
    Ok(T::default())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use tempfile::TempDir;

    struct Dirs {
        _tmp: TempDir,
        data: PathBuf,
        legacy: PathBuf,
    }

    fn dirs() -> Dirs {
        let tmp = tempfile::Builder::new()
            .prefix("kaka_storage_")
            .tempdir()
            .unwrap();
        let data = tmp.path().join("data").join(APP_ID);
        let legacy = tmp
            .path()
            .join("cache")
            .join("com.aironheart.lala")
            .join("config");
        fs::create_dir_all(&legacy).unwrap();
        Dirs {
            _tmp: tmp,
            data,
            legacy,
        }
    }

    fn storage(d: &Dirs) -> LocalStorage {
        LocalStorage::new(&d.data, &d.legacy)
    }

    fn names(dir: &Path) -> Vec<String> {
        fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect()
    }

    #[test]
    fn first_start_imports_lala_custom_trainers_and_config_once() {
        let d = dirs();
        fs::write(
            d.legacy.join("library.json"),
            json!([
                {"name": "Online", "app_id": 1, "cover_image_url": "https://x", "trainers": []},
                {"name": "Mine", "app_id": 2000000000u64, "cover_image_path": "", "trainer_path": "/t/mine.exe"}
            ])
            .to_string(),
        )
        .unwrap();
        fs::write(
            d.legacy.join("config.json"),
            json!({"language": "German", "custom_steam_path": "/s"}).to_string(),
        )
        .unwrap();

        let s = storage(&d);
        let entries = s.read_library();
        assert_eq!(
            entries.iter().map(|e| e.name.as_str()).collect::<Vec<_>>(),
            ["Mine"]
        );
        assert!(d.data.join("library.json").exists(), "import is persisted");

        let config = s.read_config();
        assert_eq!(config.language.as_deref(), Some("German"));
        assert_eq!(config.steam_path, "/s");
        assert!(
            d.legacy.join("library.json").exists(),
            "the legacy files are left untouched"
        );
    }

    #[test]
    fn writes_are_ignored_before_load_and_are_atomic_after() {
        let d = dirs();
        let s = storage(&d);
        let entry = TrainerEntry::new("x", "A", "/t/a.exe");
        s.write_library(std::slice::from_ref(&entry)).unwrap();
        assert!(!d.data.join("library.json").exists());

        s.read_library();
        s.write_library(&[entry]).unwrap();
        assert_eq!(storage(&d).read_library()[0].name, "A");
        assert!(!names(&d.data).contains(&"library.json.tmp".to_owned()));
    }

    #[test]
    fn quarantine_collision_preserves_both_files_and_blocks_saves() {
        let d = dirs();
        fs::create_dir_all(&d.data).unwrap();
        for name in [LIBRARY_FILE_NAME, CONFIG_FILE_NAME] {
            let file = d.data.join(name);
            fs::write(&file, "{broken").unwrap();
            fs::File::open(file)
                .unwrap()
                .set_modified(UNIX_EPOCH)
                .unwrap();
            fs::write(d.data.join(format!("{name}.corrupt-0")), "previous").unwrap();
        }
        let s = storage(&d);
        s.read_library();
        s.read_config();
        assert!(s.write_library(&[]).is_err());
        assert!(s.write_config(&AppConfig::default()).is_err());
        for name in [LIBRARY_FILE_NAME, CONFIG_FILE_NAME] {
            assert_eq!(fs::read(d.data.join(name)).unwrap(), b"{broken");
            assert_eq!(
                fs::read(d.data.join(format!("{name}.corrupt-0"))).unwrap(),
                b"previous"
            );
        }
    }

    #[test]
    fn a_stale_temp_link_cannot_overwrite_a_protected_file() {
        let d = dirs();
        fs::create_dir_all(d.data.join(LIBRARY_FILE_NAME)).unwrap();
        let original = d.data.join(LIBRARY_FILE_NAME).join("original");
        fs::write(&original, "keep").unwrap();
        std::os::unix::fs::symlink(&original, d.data.join("config.json.tmp")).unwrap();
        let s = storage(&d);
        s.read_config();
        s.write_config(&AppConfig::default()).unwrap();
        assert_eq!(fs::read(&original).unwrap(), b"keep");
        assert!(!d.data.join(CONFIG_FILE_NAME).is_symlink());
    }

    #[test]
    fn io_errors_are_not_quarantined_or_overwritten() {
        let d = dirs();
        fs::create_dir_all(d.data.join(LIBRARY_FILE_NAME)).unwrap();
        fs::create_dir(d.data.join(CONFIG_FILE_NAME)).unwrap();
        let s = storage(&d);
        s.read_library();
        s.read_config();
        assert!(s.write_library(&[]).is_err());
        assert!(s.write_config(&AppConfig::default()).is_err());
        for name in [LIBRARY_FILE_NAME, CONFIG_FILE_NAME] {
            assert!(d.data.join(name).is_dir());
        }
    }

    #[test]
    fn a_corrupt_library_is_moved_aside_instead_of_being_overwritten() {
        let d = dirs();
        fs::create_dir_all(&d.data).unwrap();
        fs::write(d.data.join("library.json"), "{broken").unwrap();
        let s = storage(&d);
        assert!(s.read_library().is_empty());
        s.write_library(&[TrainerEntry::new("n", "New", "/t/n.exe")])
            .unwrap();
        let names = names(&d.data);
        assert_eq!(
            names
                .iter()
                .filter(|n| n.starts_with("library.json.corrupt-"))
                .count(),
            1
        );
        assert!(names.contains(&"library.json".to_owned()));
    }

    #[test]
    fn a_library_that_is_not_a_list_is_quarantined_too() {
        let d = dirs();
        fs::create_dir_all(&d.data).unwrap();
        fs::write(d.data.join("library.json"), "{\"a\": 1}").unwrap();
        assert!(storage(&d).read_library().is_empty());
        assert!(
            names(&d.data)
                .iter()
                .any(|n| n.starts_with("library.json.corrupt-"))
        );
    }

    #[test]
    fn favourites_survive_reopening_and_do_not_replace_invalid_data() {
        let d = dirs();
        let key = vec![(crate::ce_state::RecordKind::Script, "Ammo".to_owned())];
        let store = storage(&d);
        let path = store.data_dir().join("favourites.json");
        assert!(store.favourites("a", None).unwrap().is_empty());
        assert!(!path.exists());
        store.favourites("a", Some((key.clone(), true))).unwrap();
        assert!(storage(&d).favourites("a", None).unwrap().contains(&key));
        assert!(store.favourites("b", None).unwrap().is_empty());
        store.favourites("b", Some((key.clone(), true))).unwrap();
        assert!(
            store
                .favourites("a", Some((key.clone(), false)))
                .unwrap()
                .is_empty()
        );
        assert!(store.favourites("b", None).unwrap().contains(&key));
        fs::write(&path, "broken").unwrap();
        assert!(store.favourites("b", Some((key, false))).is_err());
        assert_eq!(fs::read_to_string(path).unwrap(), "broken");
    }

    #[test]
    fn config_round_trip() {
        let d = dirs();
        let s = storage(&d);
        s.read_config();
        let saved = AppConfig {
            language: Some("中文".into()),
            steam_path: "/steam".into(),
            cheat_engine_path: "/ce/cheatengine-x86_64.exe".into(),
        };
        s.write_config(&saved).unwrap();
        assert_eq!(storage(&d).read_config(), saved);

        s.write_config(&AppConfig {
            cheat_engine_path: String::new(),
            ..saved
        })
        .unwrap();
        let text = fs::read_to_string(d.data.join(CONFIG_FILE_NAME)).unwrap();
        assert!(
            !text.contains("cheat_engine_path"),
            "an unset Cheat Engine keeps the KaKa 1.x format: {text}"
        );
    }

    /// Files written by the Flutter build (KaKa 1.x) load unchanged and re-save byte-identical.
    #[test]
    fn flutter_written_files_round_trip_byte_identical() {
        let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/flutter");
        let d = dirs();
        fs::create_dir_all(&d.data).unwrap();
        for name in [LIBRARY_FILE_NAME, CONFIG_FILE_NAME] {
            fs::copy(fixtures.join(name), d.data.join(name)).unwrap();
        }
        let s = storage(&d);
        let library = s.read_library();
        let config = s.read_config();
        assert_eq!(library.len(), 3);
        assert_eq!(library[0].name, "ELDEN RING \"Deluxe\" ® – 艾尔登法环");
        assert_eq!(library[0].steam_app_id, Some(1245620));
        assert_eq!(library[1].steam_app_id, None);
        assert_eq!(
            library[2].steam_app_id,
            Some(3123456789),
            "non-Steam shortcut ids exceed i32"
        );
        assert_eq!(config.language.as_deref(), Some("中文"));

        s.write_library(&library).unwrap();
        s.write_config(&config).unwrap();
        for name in [LIBRARY_FILE_NAME, CONFIG_FILE_NAME] {
            assert_eq!(
                fs::read(d.data.join(name)).unwrap(),
                fs::read(fixtures.join(name)).unwrap(),
                "{name} differs"
            );
        }
    }
}
