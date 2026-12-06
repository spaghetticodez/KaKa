//! Runs the real companion script under a stand-in for Cheat Engine's Lua API
//! (tests/stub_ce.lua) and reads its state file with the real parser: the
//! KaKa <-> companion protocol is checked end to end without Cheat Engine.

use std::fs;
use std::path::Path;
use std::process::Command;

use kaka_core::ce_companion::companion_lua;
use kaka_core::ce_state::{RecordKind, parse_state};

/// `$KAKA_LUA`, else the first of lua5.4 / lua5.3 / lua on PATH. Cheat Engine
/// embeds Lua 5.3; the script uses nothing newer.
fn lua() -> Option<String> {
    if let Ok(lua) = std::env::var("KAKA_LUA") {
        return Some(lua);
    }
    ["lua5.4", "lua5.3", "lua"]
        .into_iter()
        .map(String::from)
        .find(|l| {
            Command::new(l)
                .arg("-v")
                .output()
                .is_ok_and(|o| o.status.success())
        })
}

/// Runs the companion for `dir` under the stub: `setup` before it, `driver` after.
fn run(lua: &str, dir: &Path, setup: &str, driver: &str) {
    let stub = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/stub_ce.lua"))
        .unwrap();
    let companion = companion_lua(
        "/t/my tables/x.CT",
        &dir.to_string_lossy(),
        &["Missing.exe".into(), "Game-Win64-Shipping.exe".into()],
        "/",
    );
    let script = dir.join("run.lua");
    fs::write(&script, format!("{stub}\n{setup}\n{companion}\n{driver}")).unwrap();
    let out = Command::new(lua).arg(&script).output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn the_blank_window_stays_when_user32_cannot_be_verified() {
    let Some(lua) = lua() else {
        assert!(std::env::var_os("CI").is_none(), "CI must install lua5.4");
        return;
    };
    for setup in ["STUB.code_differs = true", "STUB.no_user32 = true"] {
        let tmp = tempfile::tempdir().unwrap();
        let driver = r#"
STUB.run(4)
assert(STUB.visible[200] == true, "left alone")
for _, call in ipairs(STUB.native_calls) do
  error("no native call may happen")
end
assert(STUB.loaded ~= nil, "the companion itself keeps working")
"#;
        run(&lua, tmp.path(), setup, driver);
        assert!(tmp.path().join("state.tsv").exists(), "{setup}");
    }
}

#[test]
fn companion_attaches_loads_the_table_and_follows_commands() {
    let Some(lua) = lua() else {
        assert!(std::env::var_os("CI").is_none(), "CI must install lua5.4");
        eprintln!("skipped: no lua interpreter");
        return;
    };
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    fs::write(
        dir.join("commands.tsv"),
        // The last line is incomplete (KaKa still writing it): must be ignored.
        "1\ton\t1\n2\tset\t2\t250\n3\ton\t4\n4\toff\t99\n5\ton\t3\n6\ton\t1",
    )
    .unwrap();
    let driver = r#"
STUB.run(3)
assert(STUB.loaded == "/t/my tables/x.CT", "table loaded")
assert(STUB.save.FileName == STUB.loaded, "Ctrl+S saves the user's table")
assert(package.path:find("/t/my tables/?.lua", 1, true), "table folder on package.path")
assert(STUB.own_handler_called, "the table's own failure handler still runs")
local list = getAddressList()
assert(list.getMemoryRecordByID(3).OnActivationFailure == STUB.own_failure_handler,
  "the table's own failure handler is put back")
assert(list.getMemoryRecordByID(1).OnActivationFailure == nil, "no handler left behind")
assert(STUB.visible[200] == false, "Cheat Engine's blank application window is hidden")
assert(STUB.visible[100] and STUB.visible[300], "the main form and other processes stay visible")
-- Wine shows it again: the next tick hides it again.
STUB.visible[200] = true
STUB.run(1)
assert(STUB.visible[200] == false, "hidden again")
"#;
    run(&lua, dir, "", driver);

    let text = fs::read_to_string(dir.join("state.tsv")).unwrap();
    assert!(!text.contains('\r'), "binary mode: no CRLF");
    let state = parse_state(&text).unwrap();
    assert_eq!(
        (state.pid, state.process.as_str(), state.ack),
        (4242, "Game-Win64-Shipping.exe", 5)
    );
    let rec = |id: u32| state.records.iter().find(|r| r.id == id).unwrap();
    assert_eq!(rec(0).kind, RecordKind::Group);
    assert_eq!(rec(1).kind, RecordKind::Script);
    assert!(rec(1).active);
    assert_eq!(
        rec(1).description,
        "Infinite ammo",
        "tab replaced by a space"
    );
    assert_eq!(rec(2).value, "250");
    assert_eq!(rec(2).parent, Some(0));
    assert_eq!(rec(2).options.len(), 2);
    assert!(!rec(3).active);
    assert!(!rec(4).active, "the one-shot entry switched itself off");
    assert_eq!(
        state.errors,
        [
            (4, "no entry 99".to_owned()),
            (5, "could not switch on: The aobscan failed".to_owned())
        ],
        "a one-shot entry that switches itself off is not an error, and the \
         last command is not applied again on later ticks"
    );
    assert!(!dir.join("state.tmp").exists());
}
