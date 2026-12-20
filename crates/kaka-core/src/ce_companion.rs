//! KaKa's companion for Cheat Engine: a generated wrapper table whose Lua
//! script attaches Cheat Engine to the game, loads the user's table, and
//! mirrors it to files KaKa reads (see `ce_state`). KaKa itself never touches
//! game memory and never runs anything from the user's table.

use std::fs;
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use crate::proton::{
    ProcessInfo, TRAINER_MARKER_ENV, WINE_HELPERS, exe_name, normalize, wine_path,
};

/// The fixed part of the companion script; [`companion_lua`] puts the
/// generated `KAKA = {...}` block in front of it.
const COMPANION_LUA: &str = include_str!("ce_companion.lua");

/// Windows processes of a prefix that are never the game, besides
/// [`WINE_HELPERS`].
const NOT_GAMES: [&str; 1] = ["lsass.exe"];

/// A Lua string literal for any text: `\`, `"` and control characters are
/// escaped as `\ddd` (always three digits, so a following digit stays literal).
pub fn lua_string(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            c if c.is_ascii_control() => out.push_str(&format!("\\{:03}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Escapes text for an XML element body.
fn xml_escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// `C:\...` / `Z:/...`: the argv[0] of a Wine process.
fn is_windows_path(arg: &str) -> bool {
    let b = arg.as_bytes();
    b.len() > 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && matches!(b[2], b'\\' | b'/')
}

/// Executable names of the Windows processes running in the game's prefix,
/// best guess first: Unreal's `*-Shipping.exe` (the real game behind its
/// launcher stub), then the newest process. Wine services, crash reporters
/// (Unity's crash handler starts after the game), Cheat Engine and everything
/// KaKa started are left out.
pub fn attach_candidates(processes: &[ProcessInfo], compat_data_path: &str) -> Vec<String> {
    let compat = normalize(compat_data_path);
    let mut found: Vec<(bool, i32, String)> = processes
        .iter()
        .filter(|p| !p.env.contains_key(TRAINER_MARKER_ENV))
        .filter(|p| {
            p.env
                .get("STEAM_COMPAT_DATA_PATH")
                .is_some_and(|c| normalize(c) == compat)
        })
        .filter_map(|p| {
            let arg0 = p.cmdline.first().filter(|a| is_windows_path(a))?;
            let name = exe_name(arg0);
            let lower = name.to_lowercase();
            let skip = !lower.ends_with(".exe")
                || WINE_HELPERS.contains(&lower.as_str())
                || NOT_GAMES.contains(&lower.as_str())
                || lower.contains("crash")
                || lower.starts_with("cheatengine");
            (!skip).then(|| (lower.contains("-shipping"), p.pid, name))
        })
        .collect();
    found.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.cmp(&a.1)));
    let mut names: Vec<String> = Vec::new();
    for (_, _, name) in found {
        if !names.iter().any(|n| n.eq_ignore_ascii_case(&name)) {
            names.push(name);
        }
    }
    names
}

/// Where the companion of one entry lives: `<state>/kaka/ce/<id>`.
/// Preserve normal IDs. Encode unusual imports in a separate namespace so
/// stripping punctuation cannot merge two entries' command queues.
pub fn companion_dir(state_root: &Path, entry_id: &str) -> PathBuf {
    let root = state_root.join("ce");
    if !entry_id.is_empty()
        && entry_id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
    {
        return root.join(entry_id);
    }
    let hex: String = entry_id.bytes().map(|b| format!("{b:02x}")).collect();
    root.join(format!("~{hex}"))
}

/// The companion script. Paths are host paths; Cheat Engine sees them via `Z:`.
/// `sep` is `\` for Cheat Engine, `/` for the Lua test harness (host paths).
pub fn companion_lua(table: &str, dir: &str, candidates: &[String], sep: &str) -> String {
    let table_dir = Path::new(table)
        .parent()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();
    let host = sep == "/";
    let path = |p: &str| if host { p.to_owned() } else { wine_path(p) };
    let names: Vec<String> = candidates.iter().map(|c| lua_string(c)).collect();
    format!(
        "KAKA = {{\n  table = {},\n  table_dir = {},\n  dir = {},\n  sep = {},\n  candidates = {{ {} }},\n}}\n{COMPANION_LUA}",
        lua_string(&path(table)),
        lua_string(&path(&table_dir)),
        lua_string(&path(dir)),
        lua_string(sep),
        names.join(", "),
    )
}

/// A Cheat Engine table that contains only the companion script.
fn companion_table(lua: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<CheatTable CheatEngineTableVersion=\"45\">\n  <CheatEntries/>\n  <LuaScript>{}</LuaScript>\n</CheatTable>\n",
        xml_escape(lua)
    )
}

/// Resets the entry's companion folder (mode 0700) and writes `companion.CT`.
/// Returns the path to pass to Cheat Engine.
pub fn write_companion(dir: &Path, table: &str, candidates: &[String]) -> io::Result<PathBuf> {
    use std::os::unix::fs::DirBuilderExt;

    // Check ce/ before creating anything below it, then the entry before chmod or reset.
    for path in dir.parent().into_iter().chain([dir]) {
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(path)?;
        if !fs::symlink_metadata(path)?.is_dir() {
            return Err(io::Error::other("expected a real companion directory"));
        }
    }
    fs::set_permissions(dir, fs::Permissions::from_mode(0o700))?;
    for stale in ["state.tsv", "state.tmp", "commands.tsv"] {
        match fs::remove_file(dir.join(stale)) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
            _ => {}
        }
    }
    let lua = companion_lua(table, &dir.to_string_lossy(), candidates, "\\");
    let path = dir.join("companion.CT");
    // Replace the directory entry, never truncate a linked file in place.
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    io::Write::write_all(&mut tmp, companion_table(&lua).as_bytes())?;
    tmp.persist(&path)?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lua_strings_escape_quotes_backslashes_and_control_characters() {
        assert_eq!(lua_string(r#"Z:\a "b""#), r#""Z:\\a \"b\"""#);
        assert_eq!(lua_string("x\n1\u{7f}"), r#""x\0101\127""#);
        assert_eq!(lua_string("Ä]]--"), "\"Ä]]--\"");
    }

    #[test]
    fn picks_the_shipping_exe_then_the_newest_process_of_the_prefix() {
        let env = |compat: &str| vec![("STEAM_COMPAT_DATA_PATH", compat.to_owned())];
        let c = "/lib/compatdata/1";
        let mut kaka = env(c);
        kaka.push((TRAINER_MARKER_ENV, "1".into()));
        let procs = vec![
            ProcessInfo::new(10, env(c), &["C:\\Game\\Launcher.exe"]),
            ProcessInfo::new(12, env(c), &["C:\\Game\\Binaries\\Game-Win64-Shipping.exe"]),
            ProcessInfo::new(30, env(c), &["C:\\Game\\Helper.exe"]),
            ProcessInfo::new(31, env(c), &["C:\\windows\\system32\\services.exe"]),
            ProcessInfo::new(32, env(c), &["C:\\Game\\CrashReportClient.exe"]),
            ProcessInfo::new(33, kaka, &["Z:\\ce\\cheatengine-x86_64.exe"]),
            ProcessInfo::new(34, env(c), &["/usr/bin/python3", "proton", "Game.exe"]),
            ProcessInfo::new(35, env("/other/compatdata/2"), &["C:\\Other.exe"]),
            ProcessInfo::new(36, env(&format!("{c}/")), &["C:\\Game\\helper.EXE"]),
            ProcessInfo::new(37, env(c), &["C:\\windows\\system32\\lsass.exe"]),
            ProcessInfo::new(38, env(c), &["C:\\Game\\UnityCrashHandler64.exe"]),
        ];
        assert_eq!(
            attach_candidates(&procs, c),
            ["Game-Win64-Shipping.exe", "helper.EXE", "Launcher.exe"]
        );
    }

    #[test]
    fn companion_dirs_are_distinct_children_even_for_imported_ids() {
        let root = Path::new("/s");
        let mut paths = std::collections::HashSet::new();
        for id in ["abc", "../a b/c", "a/bc", "..", "", "/", "~2f", "ä"] {
            let path = companion_dir(root, id);
            assert_eq!(path.parent(), Some(Path::new("/s/ce")));
            assert!(paths.insert(path), "collision for {id:?}");
        }
        assert_eq!(companion_dir(root, "abc"), Path::new("/s/ce/abc"));
        assert_eq!(
            companion_dir(Path::new("/s"), "lala-123"),
            Path::new("/s/ce/lala-123")
        );
    }

    #[test]
    fn generation_replaces_links_without_writing_through_them() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = companion_dir(tmp.path(), "abc");
        fs::create_dir_all(&dir).unwrap();
        let original = tmp.path().join("original.CT");
        fs::write(&original, "keep").unwrap();
        let path = dir.join("companion.CT");
        std::os::unix::fs::symlink(&original, &path).unwrap();
        write_companion(&dir, "/t/game.CT", &[]).unwrap();
        assert!(fs::read_to_string(&original).unwrap() == "keep");
        assert!(fs::symlink_metadata(path).unwrap().is_file());
    }

    #[test]
    fn generation_refuses_redirected_directories_before_reset() {
        for redirect_root in [false, true] {
            let tmp = tempfile::tempdir().unwrap();
            let dir = companion_dir(tmp.path(), "abc");
            let link = if redirect_root {
                dir.parent().unwrap()
            } else {
                &dir
            };
            let outside = tmp.path().join("outside");
            fs::create_dir_all(link.parent().unwrap()).unwrap();
            fs::create_dir(&outside).unwrap();
            std::os::unix::fs::symlink(&outside, link).unwrap();
            fs::create_dir_all(&dir).unwrap();
            let state = dir.join("state.tsv");
            fs::write(&state, "keep").unwrap();
            assert!(write_companion(&dir, "/t/game.CT", &[]).is_err());
            assert_eq!(fs::read_to_string(state).unwrap(), "keep");
            assert!(!dir.join("companion.CT").exists());
        }
    }

    #[test]
    fn the_companion_table_carries_the_script_and_z_drive_paths() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("ce/abc");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("state.tsv"), "old").unwrap();
        fs::write(dir.join("commands.tsv"), "9\ton\t1\n").unwrap();
        let path = write_companion(&dir, "/t/my tables/x.CT", &["G.exe".into()]).unwrap();
        assert!(!dir.join("state.tsv").exists() && !dir.join("commands.tsv").exists());
        let text = fs::read_to_string(&path).unwrap();
        assert!(
            text.contains(r#"table = "Z:\\t\\my tables\\x.CT""#),
            "{text}"
        );
        assert!(text.contains(r#"table_dir = "Z:\\t\\my tables""#));
        assert!(text.contains(r#"candidates = { "G.exe" }"#));
        assert!(
            text.contains("seq &lt;= last_seq") && !text.contains("seq <= last_seq"),
            "the Lua is XML-escaped"
        );
        let mode = fs::metadata(&dir).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o700);
    }
}
