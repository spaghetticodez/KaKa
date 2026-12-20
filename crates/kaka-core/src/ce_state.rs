//! The files KaKa and its Cheat Engine companion exchange (protocol 1):
//! `state.tsv`, rewritten by the companion every 0.5 s, and `commands.tsv`,
//! appended by KaKa. Tab-separated; values never contain tabs or newlines.

use rustix::fs::{Mode, OFlags, open};
use std::collections::HashMap;
use std::fs::File;
use std::io::{self, Write};
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime};

pub const PROTOCOL: &str = "KAKA-CE 1";

/// Cheat Engine's `vtAutoAssembler` and `vtGrouped` (bin/defines.lua).
const VT_AUTO_ASSEMBLER: u32 = 11;
const VT_GROUPED: u32 = 14;
/// The companion writes twice a second; older state means it stopped.
const STALE_AFTER: Duration = Duration::from_secs(3);
/// How long a command may wait for its ack (a restarted Cheat Engine never acks).
pub const PENDING_FOR: Duration = Duration::from_secs(5);

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum RecordKind {
    Group,
    /// Auto Assembler script: a switch.
    Script,
    /// A value; switching it on freezes it.
    Value,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CeRecord {
    pub id: u32,
    pub parent: Option<u32>,
    pub kind: RecordKind,
    pub active: bool,
    pub value: String,
    pub description: String,
    /// `(value, label)` from the entry's dropdown list.
    pub options: Vec<(String, String)>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CeState {
    /// Process Cheat Engine is attached to; 0 when none.
    pub pid: u32,
    /// The candidate name the companion attached to ("" if the user attached).
    pub process: String,
    /// Last command sequence number the companion processed.
    pub ack: u64,
    pub records: Vec<CeRecord>,
    /// `(sequence, message)` of failed commands, newest last.
    pub errors: Vec<(u64, String)>,
}

/// What a panel row depends on: when it changes, the rows are rebuilt.
pub type Shape = Vec<(u32, Option<u32>, RecordKind, String, Vec<(String, String)>)>;

impl CeState {
    /// Records directly under `parent` (`None`: top level), in table order.
    pub fn children(&self, parent: Option<u32>) -> impl Iterator<Item = &CeRecord> {
        self.records.iter().filter(move |r| r.parent == parent)
    }

    /// The table's structure without its live values and switch states.
    pub fn shape(&self) -> Shape {
        self.records
            .iter()
            .map(|r| {
                (
                    r.id,
                    r.parent,
                    r.kind,
                    r.description.clone(),
                    r.options.clone(),
                )
            })
            .collect()
    }
}

/// Commands the companion has not processed yet, per record. A panel keeps
/// showing what the user chose until the companion acknowledges it, instead
/// of flipping back to the state from before the click.
#[derive(Debug, Default)]
pub struct Pending(HashMap<u32, (u64, Instant)>);

impl Pending {
    pub fn sent(&mut self, id: u32, seq: u64, now: Instant) {
        let slot = self.0.entry(id).or_insert((seq, now));
        if seq >= slot.0 {
            *slot = (seq, now);
        }
    }

    /// Forgets commands up to `ack` and those older than [`PENDING_FOR`].
    pub fn settle(&mut self, ack: u64, now: Instant) {
        self.0
            .retain(|_, (seq, at)| *seq > ack && now.duration_since(*at) <= PENDING_FOR);
    }

    pub fn waits(&self, id: u32) -> bool {
        self.0.contains_key(&id)
    }
}

// Stay exact even on Lua builds using doubles for numbers. Keep in sync with apply().
const MAX_SEQ: u64 = (1 << 53) - 1;

fn sequence(text: &str) -> Option<u64> {
    let n = text.parse::<u64>().ok()?;
    (!text.starts_with('+') && n <= MAX_SEQ).then_some(n)
}

/// `None` unless the text is a complete state file (header ... `END`).
/// `\r\n` line ends are accepted (`str::lines` drops the `\r`).
pub fn parse_state(text: &str) -> Option<CeState> {
    let mut lines = text.lines();
    if lines.next()? != PROTOCOL {
        return None;
    }
    let mut state = CeState::default();
    let mut ack = None;
    for line in lines.by_ref() {
        let fields: Vec<&str> = line.split('\t').collect();
        match fields.as_slice() {
            ["attached", pid, name] => {
                state.pid = pid.parse().ok()?;
                state.process = (*name).to_owned();
            }
            ["ack", seq] if ack.is_none() => ack = Some(sequence(seq)?),
            ["rec", id, parent, vt, active, group, value, description] => {
                let vt: u32 = vt.parse().ok()?;
                let kind = if *group == "1" || vt == VT_GROUPED {
                    RecordKind::Group
                } else if vt == VT_AUTO_ASSEMBLER {
                    RecordKind::Script
                } else {
                    RecordKind::Value
                };
                state.records.push(CeRecord {
                    id: id.parse().ok()?,
                    parent: parent.parse::<u32>().ok(),
                    kind,
                    active: *active == "1",
                    value: (*value).to_owned(),
                    description: (*description).to_owned(),
                    options: Vec::new(),
                });
            }
            ["opt", id, value, label] => {
                let id: u32 = id.parse().ok()?;
                let record = state.records.iter_mut().rev().find(|r| r.id == id)?;
                record
                    .options
                    .push(((*value).to_owned(), (*label).to_owned()));
            }
            ["err", seq, message] => state
                .errors
                .push((seq.parse().ok()?, (*message).to_owned())),
            ["END"] => {
                state.ack = ack?;
                return lines.next().is_none().then_some(state);
            }
            _ => return None,
        }
    }
    None
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    On(u32),
    Off(u32),
    Set(u32, String),
}

impl Command {
    /// `None` when a value contains a tab or a line break.
    pub fn to_line(&self, seq: u64) -> Option<String> {
        match self {
            Self::On(id) => Some(format!("{seq}\ton\t{id}\n")),
            Self::Off(id) => Some(format!("{seq}\toff\t{id}\n")),
            Self::Set(id, value) if !value.contains(['\t', '\r', '\n']) => {
                Some(format!("{seq}\tset\t{id}\t{value}\n"))
            }
            Self::Set(..) => None,
        }
    }
}

/// Serialises senders: two concurrent sends must not reuse a sequence number.
static SEND: Mutex<()> = Mutex::new(());

fn invalid_history() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "invalid command history")
}

// Never finish an interrupted command with bytes from the next one.
fn history_sequence(text: &str) -> Option<u64> {
    if !text.is_empty() && !text.ends_with('\n') {
        return None;
    }
    let mut last = 0;
    for line in text.lines() {
        let mut fields = line.split('\t');
        let seq = sequence(fields.next()?)?;
        let verb = fields.next()?;
        let id = fields.next()?;
        if seq <= last || id.starts_with('+') || id.parse::<u32>().is_err() {
            return None;
        }
        match (verb, fields.next()) {
            ("on" | "off", None) => (),
            ("set", Some(value)) if !value.contains('\r') && fields.next().is_none() => (),
            _ => return None,
        }
        last = seq;
    }
    Some(last)
}

// Do not follow links or block a worker on a named pipe.
fn exchange_file(path: &Path, flags: OFlags) -> io::Result<File> {
    let flags = flags | OFlags::CLOEXEC | OFlags::NOFOLLOW | OFlags::NONBLOCK;
    let file = File::from(open(path, flags, Mode::RUSR | Mode::WUSR)?);
    let meta = file.metadata()?;
    if !meta.is_file() || meta.nlink() != 1 {
        return Err(io::Error::other("expected a private companion file"));
    }
    Ok(file)
}

/// Append after both queued and acknowledged commands, even if the file was lost.
pub fn send(dir: &Path, command: &Command) -> io::Result<u64> {
    let _guard = SEND.lock().unwrap_or_else(|p| p.into_inner());
    let path = dir.join("commands.tsv");
    // Append to the same file we validated, or exclusively create a new one.
    let (history, last) = match exchange_file(&path, OFlags::RDWR | OFlags::APPEND) {
        Ok(file) => {
            let text = io::read_to_string(&file)?;
            (
                Some(file),
                history_sequence(&text).ok_or_else(invalid_history)?,
            )
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => (None, 0),
        Err(e) => return Err(e),
    };
    // Recheck on the worker, not just at the panel's last refresh. Never queue
    // actions for a missing or stale companion to pick up on reconnection.
    let state = read_state(dir).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::NotConnected,
            "Cheat Engine companion unavailable",
        )
    })?;
    let seq = last
        .max(state.ack)
        .checked_add(1)
        .filter(|n| *n <= MAX_SEQ)
        .ok_or_else(invalid_history)?;
    let line = command
        .to_line(seq)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "tab or line break in value"))?;
    let mut file = match history {
        Some(file) => file,
        None => exchange_file(
            &path,
            OFlags::CREATE | OFlags::EXCL | OFlags::WRONLY | OFlags::APPEND,
        )?,
    };
    // One write per line: the companion only reads complete lines.
    file.write_all(line.as_bytes())?;
    Ok(seq)
}

/// The companion's last complete state, if it wrote one recently.
pub fn read_state(dir: &Path) -> Option<CeState> {
    let file = exchange_file(&dir.join("state.tsv"), OFlags::RDONLY).ok()?;
    let modified = file.metadata().ok()?.modified().ok()?;
    if SystemTime::now().duration_since(modified).ok()? > STALE_AFTER {
        return None;
    }
    parse_state(&io::read_to_string(file).ok()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    const SAMPLE: &str = "KAKA-CE 1\nattached\t4242\tGame-Win64-Shipping.exe\nack\t2\n\
rec\t0\t-1\t14\t0\t1\t\tPlayer\nrec\t1\t0\t11\t1\t0\t<script>\tInfinite ammo\n\
rec\t2\t0\t2\t0\t0\t100\tGold\nopt\t2\t0\tNone\nopt\t2\t9999\tRich\n\
rec\t3\t-1\t0\t0\t1\t\tStats\n\
err\t2\tno entry 99\nEND\n";

    #[test]
    fn children_follow_parent_ids_and_shape_ignores_values() {
        let s = parse_state(SAMPLE).unwrap();
        let ids = |p| s.children(p).map(|r| r.id).collect::<Vec<_>>();
        assert_eq!(ids(None), [0, 3]);
        assert_eq!(ids(Some(0)), [1, 2]);
        let changed = parse_state(&SAMPLE.replace("\t100\tGold", "\t5\tGold")).unwrap();
        assert_eq!(s.shape(), changed.shape());
        let renamed = parse_state(&SAMPLE.replace("\tGold\n", "\tGems\n")).unwrap();
        assert_ne!(s.shape(), renamed.shape(), "a new name needs a new row");
    }

    #[test]
    fn shape_tracks_changed_dropdown_labels_and_values_even_at_the_same_length() {
        let original = parse_state(SAMPLE).unwrap().shape();
        for replacement in ["9999\tMany", "42\tRich"] {
            let next = parse_state(&SAMPLE.replace("9999\tRich", replacement)).unwrap();
            assert_ne!(original, next.shape());
        }
    }

    #[test]
    fn pending_commands_wait_for_the_ack_or_expire() {
        let t0 = Instant::now();
        let mut p = Pending::default();
        p.sent(1, 4, t0);
        p.sent(2, 5, t0);
        p.settle(4, t0);
        assert!(!p.waits(1), "acknowledged");
        assert!(p.waits(2));
        p.sent(2, 6, t0);
        p.settle(5, t0);
        assert!(
            p.waits(2),
            "the newer command for the same entry still waits"
        );
        // Cheat Engine restarted: its sequence starts again, the old command never acks.
        p.settle(0, t0 + PENDING_FOR + Duration::from_millis(1));
        assert!(!p.waits(2), "expired");
    }

    #[test]
    fn parses_a_complete_state() {
        let s = parse_state(SAMPLE).unwrap();
        assert_eq!(
            (s.pid, s.process.as_str(), s.ack),
            (4242, "Game-Win64-Shipping.exe", 2)
        );
        assert_eq!(s.records.len(), 4);
        assert_eq!(s.records[0].kind, RecordKind::Group);
        assert_eq!(s.records[0].parent, None);
        assert_eq!(s.records[1].kind, RecordKind::Script);
        assert!(s.records[1].active);
        assert_eq!(s.records[2].kind, RecordKind::Value);
        assert_eq!(s.records[2].parent, Some(0));
        assert_eq!(
            s.records[2].options,
            [("0".into(), "None".into()), ("9999".into(), "Rich".into())]
        );
        assert_eq!(
            s.records[3].kind,
            RecordKind::Group,
            "a group header of type 0, as Cheat Engine 7.7 reports it"
        );
        assert_eq!(s.errors, [(2, "no entry 99".to_owned())]);
    }

    #[test]
    fn accepts_windows_line_endings() {
        let crlf = SAMPLE.replace('\n', "\r\n");
        assert_eq!(parse_state(&crlf), parse_state(SAMPLE));
        assert!(parse_state(&crlf).is_some());
    }

    #[test]
    fn rejects_partial_or_foreign_files() {
        assert_eq!(
            parse_state(&SAMPLE.replace("END\n", "")),
            None,
            "still being written"
        );
        assert_eq!(parse_state(&SAMPLE.replace("KAKA-CE 1", "KAKA-CE 2")), None);
        assert_eq!(parse_state(&SAMPLE.replace("ack\t2", "ack\tx")), None);
        assert_eq!(parse_state(""), None);
    }

    #[test]
    fn redirected_exchange_files_cannot_authorize_or_receive_commands() {
        for name in ["commands.tsv", "state.tsv"] {
            let tmp = tempfile::tempdir().unwrap();
            let dir = tmp.path();
            fs::write(dir.join("state.tsv"), SAMPLE).unwrap();
            fs::write(dir.join("commands.tsv"), "1\ton\t1\n").unwrap();
            let original = dir.join("original");
            fs::rename(dir.join(name), &original).unwrap();
            std::os::unix::fs::symlink(&original, dir.join(name)).unwrap();
            assert!(send(dir, &Command::Off(1)).is_err(), "{name}");
            assert_eq!(
                fs::read_to_string(dir.join("commands.tsv")).unwrap(),
                "1\ton\t1\n"
            );
        }
    }

    #[test]
    fn interrupted_history_is_never_completed_by_another_action() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        let path = dir.join("commands.tsv");
        fs::write(dir.join("state.tsv"), SAMPLE.replace("ack\t2", "ack\t5")).unwrap();
        for tail in ["6\ton\t1", "6\tset\t2\t25", "6", "5\toff\t1\n6\ton\t1"] {
            fs::write(&path, tail).unwrap();
            let err = send(dir, &Command::Off(2)).unwrap_err();
            assert_eq!(err.kind(), io::ErrorKind::InvalidData);
            assert_eq!(fs::read(&path).unwrap(), tail.as_bytes());
        }
    }

    #[test]
    fn commands_continue_the_sequence_and_refuse_line_breaks() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        fs::write(dir.join("state.tsv"), SAMPLE.replace("ack\t2", "ack\t0")).unwrap();
        assert_eq!(send(dir, &Command::On(1)).unwrap(), 1);
        assert_eq!(send(dir, &Command::Set(2, "250".into())).unwrap(), 2);
        assert_eq!(
            send(dir, &Command::Set(2, "a\tb".into()))
                .unwrap_err()
                .kind(),
            io::ErrorKind::InvalidInput
        );
        // A KaKa restarted while Cheat Engine runs continues after the file's highest number.
        fs::write(dir.join("commands.tsv"), "7\toff\t1\n").unwrap();
        assert_eq!(send(dir, &Command::Off(3)).unwrap(), 8);
        assert_eq!(
            fs::read_to_string(dir.join("commands.tsv")).unwrap(),
            "7\toff\t1\n8\toff\t3\n"
        );
    }

    #[test]
    fn sequence_continues_after_both_history_and_ack() {
        for (ack, history, next) in [
            (0, None, 1),
            (2, None, 3),
            (2, Some(""), 3),
            (2, Some("1\ton\t1\n"), 3),
            (2, Some("7\tset\t2\t\n"), 8),
            (7, Some("7\toff\t1\n"), 8),
            (9_007_199_254_740_990_u64, None, 9_007_199_254_740_991),
        ] {
            let tmp = tempfile::tempdir().unwrap();
            let dir = tmp.path();
            let path = dir.join("commands.tsv");
            let state = SAMPLE.replace("ack\t2", &format!("ack\t{ack}"));
            fs::write(dir.join("state.tsv"), state).unwrap();
            if let Some(text) = history {
                fs::write(&path, text).unwrap();
            }
            assert_eq!(send(dir, &Command::On(1)).unwrap(), next);
            assert_eq!(
                fs::read_to_string(path).unwrap(),
                format!("{}{next}\ton\t1\n", history.unwrap_or_default())
            );
        }
    }

    #[test]
    fn invalid_or_exhausted_history_stays_untouched() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        let path = dir.join("commands.tsv");
        fs::write(dir.join("state.tsv"), SAMPLE).unwrap();
        for bad in [
            "x\ton\t1\n",
            "+3\ton\t1\n",
            "0\ton\t1\n",
            "3\ton\t2\toff\t1\n",
            "3\tset\t2\n",
            "3\tset\t2\tx\ty\n",
            "3\tbad\t2\n",
            "3\ton\t4294967296\n",
            "9007199254740991\ton\t1\n",
            "18446744073709551615\ton\t1\n",
        ] {
            fs::write(&path, bad).unwrap();
            assert_eq!(
                send(dir, &Command::On(1)).unwrap_err().kind(),
                io::ErrorKind::InvalidData
            );
            assert_eq!(fs::read(&path).unwrap(), bad.as_bytes());
        }
    }

    #[test]
    fn a_single_valid_ack_is_required_before_writing() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        for ack in [
            "",
            "ack\t1\nack\t2\n",
            "ack\t+1\n",
            "ack\t9007199254740992\n",
        ] {
            let state = SAMPLE.replace("ack\t2\n", ack);
            assert!(parse_state(&state).is_none());
            fs::write(dir.join("state.tsv"), state).unwrap();
            assert_eq!(
                send(dir, &Command::On(1)).unwrap_err().kind(),
                io::ErrorKind::NotConnected
            );
        }
        fs::write(
            dir.join("state.tsv"),
            SAMPLE.replace("ack\t2", "ack\t9007199254740991"),
        )
        .unwrap();
        assert_eq!(
            send(dir, &Command::On(1)).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
        assert!(!dir.join("commands.tsv").exists());
    }

    #[test]
    fn concurrent_senders_append_distinct_sequences_after_ack() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        fs::write(dir.join("state.tsv"), SAMPLE).unwrap();
        std::thread::scope(|scope| {
            for _ in 0..8 {
                scope.spawn(|| send(dir, &Command::On(1)).unwrap());
            }
        });
        let expected: String = (3..=10).map(|seq| format!("{seq}\ton\t1\n")).collect();
        assert_eq!(
            fs::read_to_string(dir.join("commands.tsv")).unwrap(),
            expected
        );
    }

    #[test]
    fn old_state_counts_as_no_companion() {
        let tmp = tempfile::tempdir().unwrap();
        assert_eq!(read_state(tmp.path()), None, "no file");
        let path = tmp.path().join("state.tsv");
        fs::write(&path, SAMPLE).unwrap();
        assert!(read_state(tmp.path()).is_some());
        let old = SystemTime::now() - Duration::from_secs(10);
        fs::File::options()
            .write(true)
            .open(&path)
            .unwrap()
            .set_modified(old)
            .unwrap();
        assert_eq!(read_state(tmp.path()), None);
    }
}
