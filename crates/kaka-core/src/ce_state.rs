//! The files KaKa and its Cheat Engine companion exchange (protocol 1):
//! `state.tsv`, rewritten by the companion every 0.5 s, and `commands.tsv`,
//! appended by KaKa. Tab-separated; values never contain tabs or newlines.

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::Path;
use std::sync::Mutex;
use std::time::{Duration, SystemTime};

pub const PROTOCOL: &str = "KAKA-CE 1";

/// Cheat Engine's `vtAutoAssembler` and `vtGrouped` (bin/defines.lua).
const VT_AUTO_ASSEMBLER: u32 = 11;
const VT_GROUPED: u32 = 14;
/// The companion writes twice a second; older state means it stopped.
const STALE_AFTER: Duration = Duration::from_secs(3);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

/// `None` unless the text is a complete state file (header ... `END`).
/// `\r\n` line ends are accepted (`str::lines` drops the `\r`).
pub fn parse_state(text: &str) -> Option<CeState> {
    let mut lines = text.lines();
    if lines.next()? != PROTOCOL {
        return None;
    }
    let mut state = CeState::default();
    for line in lines {
        let fields: Vec<&str> = line.split('\t').collect();
        match fields.as_slice() {
            ["attached", pid, name] => {
                state.pid = pid.parse().ok()?;
                state.process = (*name).to_owned();
            }
            ["ack", seq] => state.ack = seq.parse().ok()?,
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
            ["END"] => return Some(state),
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

/// Appends `command` to `<dir>/commands.tsv` with the next sequence number
/// (one past the highest in the file, so a restarted KaKa continues the
/// sequence of a Cheat Engine that is still running). Returns that number.
pub fn send(dir: &Path, command: &Command) -> io::Result<u64> {
    let _guard = SEND.lock().unwrap_or_else(|p| p.into_inner());
    let path = dir.join("commands.tsv");
    let last = match fs::read_to_string(&path) {
        Ok(text) => text
            .lines()
            .filter_map(|l| l.split('\t').next()?.parse::<u64>().ok())
            .max()
            .unwrap_or(0),
        Err(e) if e.kind() == io::ErrorKind::NotFound => 0,
        Err(e) => return Err(e),
    };
    let seq = last + 1;
    let line = command
        .to_line(seq)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "tab or line break in value"))?;
    let mut file = OpenOptions::new().create(true).append(true).open(&path)?;
    // One write per line: the companion only reads complete lines.
    file.write_all(line.as_bytes())?;
    Ok(seq)
}

/// The companion's last complete state, if it wrote one recently.
pub fn read_state(dir: &Path) -> Option<CeState> {
    let path = dir.join("state.tsv");
    let age = fs::metadata(&path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| SystemTime::now().duration_since(t).ok())?;
    if age > STALE_AFTER {
        return None;
    }
    parse_state(&fs::read_to_string(path).ok()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "KAKA-CE 1\nattached\t4242\tGame-Win64-Shipping.exe\nack\t2\n\
rec\t0\t-1\t14\t0\t1\t\tPlayer\nrec\t1\t0\t11\t1\t0\t<script>\tInfinite ammo\n\
rec\t2\t0\t2\t0\t0\t100\tGold\nopt\t2\t0\tNone\nopt\t2\t9999\tRich\n\
rec\t3\t-1\t0\t0\t1\t\tStats\n\
err\t2\tno entry 99\nEND\n";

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
    fn commands_continue_the_sequence_and_refuse_line_breaks() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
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
