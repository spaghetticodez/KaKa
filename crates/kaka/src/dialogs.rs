//! Alert dialogs: confirmations, launch errors; opening local files.

use std::path::Path;
use std::rc::Rc;

use adw::prelude::*;
use gtk::gio;
use kaka_core::launcher::{LaunchError, Setup};

use crate::tr;
use crate::ui::Ui;

/// Response labels are mnemonics: a literal `_` must be doubled.
pub fn response_label(text: &str) -> String {
    text.replace('_', "__")
}

/// A selectable, wrapping text block (paths and messages can be copied).
pub fn selectable(text: &str) -> gtk::ScrolledWindow {
    let label = gtk::Label::builder()
        .label(text)
        .wrap(true)
        .wrap_mode(gtk::pango::WrapMode::WordChar)
        .selectable(true)
        .xalign(0.0)
        .build();
    gtk::ScrolledWindow::builder()
        .child(&label)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .propagate_natural_height(true)
        .max_content_height(360)
        .build()
}

/// Cancel / `action` (destructive) confirmation; `on_confirm` runs on `action`.
pub fn confirm(
    ui: &Rc<Ui>,
    heading: Option<&str>,
    body: &str,
    action: &str,
    on_confirm: impl Fn() + 'static,
) {
    let dialog = adw::AlertDialog::new(heading, None);
    dialog.set_extra_child(Some(&selectable(body)));
    dialog.add_response("cancel", &response_label(&tr!("cancel")));
    dialog.add_response("confirm", &response_label(action));
    dialog.set_response_appearance("confirm", adw::ResponseAppearance::Destructive);
    dialog.set_default_response(Some("cancel"));
    dialog.set_close_response("cancel");
    dialog.connect_response(Some("confirm"), move |_, _| on_confirm());
    dialog.present(Some(&ui.window));
}

/// User-facing text for a failed launch.
pub fn launch_error_text(error: &LaunchError) -> String {
    match error {
        LaunchError::TrainerNotFound { path } => {
            tr!("trainerPathNotFound", trainerPath = path.as_str())
        }
        LaunchError::TableNotFound { path } => tr!("tableNotFound", tablePath = path.as_str()),
        LaunchError::GameNotRunning => tr!("gameNotRunning"),
        LaunchError::AmbiguousGame { expected, count } => tr!(
            "ambiguousGame",
            expected = expected.to_string(),
            count = count.to_string()
        ),
        LaunchError::ConflictingAppIds => tr!("conflictingAppIds"),
        LaunchError::WrongGame { games, .. } | LaunchError::MultipleGames { games } => {
            let list = games
                .iter()
                .map(|g| format!("• {g}"))
                .collect::<Vec<_>>()
                .join("\n");
            if let LaunchError::WrongGame { expected, .. } = error {
                tr!("wrongGame", expected = expected.to_string(), games = list)
            } else {
                tr!("multipleGamesRunning", games = list)
            }
        }
        LaunchError::ProtonNotFound { prefix } => {
            tr!("protonPathNotFound", prefix = prefix.as_str())
        }
        LaunchError::GameStarting => tr!("gameStarting"),
        LaunchError::TrainerExited {
            code,
            output,
            log_path,
        } => {
            tr!(
                "trainerExited",
                code = code.to_string(),
                output = output.as_str(),
                logPath = log_path.as_str()
            )
        }
        LaunchError::AlreadyRunning { name } => tr!("trainerAlreadyRunning", name = name.as_str()),
        LaunchError::Spawn { message, .. } => message.clone(),
    }
}

#[derive(Clone, Copy)]
pub enum EntryKind {
    Exe,
    Direct,
    Panel,
}

impl From<&kaka_core::model::TrainerEntry> for EntryKind {
    fn from(entry: &kaka_core::model::TrainerEntry) -> Self {
        if entry.table_path.is_empty() {
            Self::Exe
        } else if entry.table_direct {
            Self::Direct
        } else {
            Self::Panel
        }
    }
}

enum Report<'a> {
    Ready(&'a Setup),
    Blocked(&'a LaunchError),
    LaunchFailed(&'a LaunchError),
}

// Only fixed codes leave this boundary. Never interpolate local details or log output.
fn summary(kind: EntryKind, report: Report<'_>) -> String {
    let kind = match kind {
        EntryKind::Exe => "exe",
        EntryKind::Direct => "ct-direct",
        EntryKind::Panel => "ct-panel",
    };
    let code = |error: &LaunchError| match error {
        LaunchError::TrainerNotFound { .. } => "trainer_missing",
        LaunchError::TableNotFound { .. } => "table_missing",
        LaunchError::GameNotRunning => "game_not_running",
        LaunchError::WrongGame { .. } => "wrong_game",
        LaunchError::MultipleGames { .. } => "multiple_games",
        LaunchError::AmbiguousGame { .. } => "ambiguous_target",
        LaunchError::ConflictingAppIds => "conflicting_ids",
        LaunchError::ProtonNotFound { .. } => "proton_missing",
        LaunchError::GameStarting => "game_starting",
        LaunchError::TrainerExited { .. } => "trainer_exited",
        LaunchError::AlreadyRunning { .. } => "already_running",
        LaunchError::Spawn { .. } => "spawn_failed",
    };
    let (action, result) = match report {
        Report::Ready(setup) => {
            let ready = match setup.plan.verb {
                "run" => "ready | run",
                "runinprefix" => "ready | runinprefix",
                _ => "ready",
            };
            ("setup", ready)
        }
        Report::Blocked(error) => ("setup", code(error)),
        Report::LaunchFailed(error) => ("launch", code(error)),
    };
    format!("KaKa {} | {action} | {kind} | {result}", crate::VERSION)
}

/// Keep the local dialog's detailed text out of the copy handler.
fn present_report(ui: &Rc<Ui>, dialog: adw::AlertDialog, text: String) {
    dialog.add_response("review", &response_label(&tr!("reviewSummary")));
    let window = ui.window.clone();
    dialog.connect_response(Some("review"), move |_, _| {
        let preview =
            adw::AlertDialog::new(Some(&tr!("reviewSummary")), Some(&tr!("summaryPrivacy")));
        preview.set_extra_child(Some(&selectable(&text)));
        preview.add_response("cancel", &response_label(&tr!("cancel")));
        preview.add_response("copy", &response_label(&tr!("copySummary")));
        preview.set_close_response("cancel");
        preview.set_default_response(Some("cancel"));
        let clipboard = window.clipboard();
        let text = text.clone();
        preview.connect_response(Some("copy"), move |_, _| clipboard.set_text(&text));
        preview.present(Some(&window));
    });
    dialog.add_response("ok", &response_label(&tr!("ok")));
    dialog.set_default_response(Some("ok"));
    dialog.set_close_response("ok");
    dialog.present(Some(&ui.window));
}

/// A snapshot only: never launch from this dialog or reuse the resolved plan.
pub fn setup(ui: &Rc<Ui>, name: &str, kind: EntryKind, result: Result<Setup, LaunchError>) {
    let report = match &result {
        Ok(setup) => Report::Ready(setup),
        Err(error) => Report::Blocked(error),
    };
    let text = summary(kind, report);
    let (heading, details) = match result {
        Ok(setup) => (
            tr!("checkSetup"),
            tr!(
                "setupReady",
                game = setup.game,
                prefix = setup.plan.compat_data_path,
                proton = setup.plan.proton_script,
            ),
        ),
        Err(error) => (tr!("setupBlocked"), launch_error_text(&error)),
    };
    let dialog = adw::AlertDialog::new(Some(&heading), None);
    dialog.set_extra_child(Some(&selectable(&format!("{name}\n\n{details}"))));
    present_report(ui, dialog, text);
}

/// Why the launch failed, with "Open log" when there is a log.
pub fn launch_error(ui: &Rc<Ui>, kind: EntryKind, error: &LaunchError) {
    let dialog = adw::AlertDialog::new(Some(&tr!("launchFail")), None);
    dialog.set_extra_child(Some(&selectable(&launch_error_text(error))));
    if let Some(log) = error.log_path() {
        dialog.add_response("log", &response_label(&tr!("openLog")));
        let (window, log) = (ui.window.clone(), log.to_owned());
        dialog.connect_response(Some("log"), move |_, _| open_path(&window, Path::new(&log)));
    }
    present_report(ui, dialog, summary(kind, Report::LaunchFailed(error)));
}

/// Opens a local file in its default application, or a folder in the file manager.
pub fn open_path(window: &impl IsA<gtk::Window>, path: &Path) {
    let launcher = gtk::FileLauncher::new(Some(&gio::File::for_path(path)));
    let shown = path.display().to_string();
    launcher.launch(Some(window), gio::Cancellable::NONE, move |result| {
        if let Err(e) = result {
            eprintln!("Could not open {shown}: {e}");
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_launch_error_has_a_message_with_its_details() {
        let _guard = crate::i18n::test_lock();
        crate::i18n::set_locale("en");
        let cases = [
            (
                LaunchError::TrainerNotFound {
                    path: "/t/x.exe".into(),
                },
                "/t/x.exe",
            ),
            (
                LaunchError::TableNotFound {
                    path: "/t/x.CT".into(),
                },
                "/t/x.CT",
            ),
            (LaunchError::GameNotRunning, "Start the game first"),
            (
                LaunchError::WrongGame {
                    expected: 3123456789,
                    games: vec!["Other.exe (AppID 42)".into()],
                },
                "AppID 3123456789 is not running.\n\nDetected:\n• Other.exe (AppID 42)",
            ),
            (
                LaunchError::MultipleGames {
                    games: vec!["a.exe (AppID 1)".into(), "b.exe".into()],
                },
                "• a.exe (AppID 1)\n• b.exe",
            ),
            (
                LaunchError::ProtonNotFound {
                    prefix: "/c/7".into(),
                },
                "Prefix: /c/7",
            ),
            (
                LaunchError::AmbiguousGame {
                    expected: 42,
                    count: 2,
                },
                "2 running Proton prefixes match AppID 42",
            ),
            (LaunchError::ConflictingAppIds, "conflicting AppIDs"),
            (LaunchError::GameStarting, "still starting"),
            (
                LaunchError::TrainerExited {
                    code: -15,
                    output: "boom".into(),
                    log_path: "/l/x.log".into(),
                },
                "(exit code -15)",
            ),
            (
                LaunchError::AlreadyRunning {
                    name: "Elden".into(),
                },
                "Elden is already running.",
            ),
            (
                LaunchError::Spawn {
                    message: "No such file".into(),
                    log_path: None,
                },
                "No such file",
            ),
        ];
        for (error, expected) in cases {
            let text = launch_error_text(&error);
            assert!(text.contains(expected), "{error:?}: {text}");
        }
        let exited = launch_error_text(&LaunchError::TrainerExited {
            code: 3,
            output: "boom".into(),
            log_path: "/l/x.log".into(),
        });
        assert!(
            exited.contains("boom") && exited.ends_with("Full log: /l/x.log"),
            "{exited}"
        );
    }

    #[test]
    fn summary_does_not_copy_local_details() {
        let private = "<b>/home/FakeUser/secret.exe</b>\n\tAppID 12345";
        let mut entry = kaka_core::model::TrainerEntry::new(private, private, private);
        entry.steam_app_id = Some(12345);
        let kind = EntryKind::from(&entry);
        let cases = [
            (
                LaunchError::TrainerNotFound {
                    path: private.into(),
                },
                "trainer_missing",
            ),
            (
                LaunchError::TableNotFound {
                    path: private.into(),
                },
                "table_missing",
            ),
            (LaunchError::GameNotRunning, "game_not_running"),
            (
                LaunchError::WrongGame {
                    expected: 12345,
                    games: vec![private.into()],
                },
                "wrong_game",
            ),
            (
                LaunchError::MultipleGames {
                    games: vec![private.into()],
                },
                "multiple_games",
            ),
            (
                LaunchError::AmbiguousGame {
                    expected: 12345,
                    count: 7,
                },
                "ambiguous_target",
            ),
            (LaunchError::ConflictingAppIds, "conflicting_ids"),
            (
                LaunchError::ProtonNotFound {
                    prefix: private.into(),
                },
                "proton_missing",
            ),
            (LaunchError::GameStarting, "game_starting"),
            (
                LaunchError::TrainerExited {
                    code: 12345,
                    output: private.into(),
                    log_path: private.into(),
                },
                "trainer_exited",
            ),
            (
                LaunchError::AlreadyRunning {
                    name: private.into(),
                },
                "already_running",
            ),
            (
                LaunchError::Spawn {
                    message: private.into(),
                    log_path: Some(private.into()),
                },
                "spawn_failed",
            ),
        ];
        for (error, code) in cases {
            assert_eq!(
                summary(kind, Report::LaunchFailed(&error)),
                format!("KaKa {} | launch | exe | {code}", crate::VERSION)
            );
            assert_eq!(
                summary(kind, Report::Blocked(&error)),
                format!("KaKa {} | setup | exe | {code}", crate::VERSION)
            );
        }
        entry.table_path = private.into();
        let mut setup = Setup {
            game: private.into(),
            plan: kaka_core::launcher::LaunchPlan {
                proton_script: private.into(),
                compat_data_path: private.into(),
                client_install_path: private.into(),
                verb: "runinprefix",
            },
        };
        for (direct, label) in [(false, "ct-panel"), (true, "ct-direct")] {
            entry.table_direct = direct;
            for (verb, suffix) in [
                ("runinprefix", " | runinprefix"),
                ("run", " | run"),
                (private, ""),
            ] {
                setup.plan.verb = verb;
                assert_eq!(
                    summary(EntryKind::from(&entry), Report::Ready(&setup)),
                    format!("KaKa {} | setup | {label} | ready{suffix}", crate::VERSION)
                );
            }
        }
    }

    #[test]
    fn response_labels_keep_underscores() {
        assert_eq!(response_label("my_game.exe"), "my__game.exe");
    }
}
