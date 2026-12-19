//! "Cheats": a trainer-style panel for a table entry, driven by KaKa's Cheat
//! Engine companion (`kaka_core::ce_state`). Every text comes from the table,
//! so no row interprets Pango markup.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::time::{Duration, Instant};

use adw::prelude::*;
use gtk::glib;
use kaka_core::ce_state::{CeRecord, CeState, Command, Pending, RecordKind, Shape};
use kaka_core::model::TrainerEntry;

use crate::tr;
use crate::ui::Ui;

const REFRESH: Duration = Duration::from_millis(500);

/// The widgets of one record that follow the state.
enum Live {
    Switch(adw::SwitchRow),
    Expander(adw::ExpanderRow),
    Value {
        row: adw::ActionRow,
        freeze: gtk::Switch,
    },
    Choice {
        row: adw::ComboRow,
        freeze: gtk::Switch,
        values: Vec<String>,
    },
}

struct Panel {
    ui: Rc<Ui>,
    entry: TrainerEntry,
    title: adw::WindowTitle,
    history_warning: adw::Banner,
    content: gtk::Stack,
    group: adw::PreferencesGroup,
    rows: RefCell<Vec<gtk::Widget>>,
    live: RefCell<HashMap<u32, Live>>,
    shape: RefCell<Shape>,
    /// Set while the panel updates widgets itself: their signals must not send commands.
    updating: Cell<bool>,
    in_flight: Cell<bool>,
    open: Cell<bool>,
    /// Distinguish initial startup from a missed update after connecting.
    connected_once: Cell<bool>,
    /// Commands sent but not yet acknowledged: their rows keep the user's choice.
    pending: RefCell<Pending>,
    /// Command sequence -> description, to name failed commands.
    sent: RefCell<HashMap<u64, String>>,
    errors_seen: Cell<u64>,
    last_ack: Cell<u64>,
}

pub fn open(ui: &Rc<Ui>, entry: TrainerEntry) {
    let title = adw::WindowTitle::new(&tr!("cheats"), &tr!("cheatsWaiting"));
    let header = adw::HeaderBar::new();
    header.set_title_widget(Some(&title));
    let group = adw::PreferencesGroup::new();
    let page = adw::PreferencesPage::new();
    page.add(&group);
    let content = gtk::Stack::new();
    content.add_named(&page, Some("controls"));
    let disconnected = adw::StatusPage::builder()
        .icon_name("dialog-warning-symbolic")
        .title(tr!("cheatsDisconnected"))
        .build();
    content.add_named(&disconnected, Some("disconnected"));
    let toolbar = adw::ToolbarView::new();
    toolbar.add_top_bar(&header);
    let history_warning = adw::Banner::new(&tr!("cheatsHistoryInvalid"));
    // Hide the whole widget so its accessible name is absent until a send fails.
    history_warning.set_visible(false);
    history_warning.set_revealed(true);
    toolbar.add_top_bar(&history_warning);
    toolbar.set_content(Some(&content));
    let dialog = adw::Dialog::builder()
        .title(format!("{} · {}", tr!("cheats"), entry.name))
        .content_width(560)
        .content_height(680)
        .child(&toolbar)
        .build();

    let panel = Rc::new(Panel {
        ui: Rc::clone(ui),
        entry,
        title,
        history_warning,
        content,
        group,
        rows: RefCell::default(),
        live: RefCell::default(),
        shape: RefCell::default(),
        updating: Cell::new(false),
        in_flight: Cell::new(false),
        open: Cell::new(true),
        connected_once: Cell::new(false),
        pending: RefCell::default(),
        sent: RefCell::default(),
        errors_seen: Cell::new(0),
        last_ack: Cell::new(0),
    });
    {
        // Row closures hold the panel and the panel holds the rows: break the
        // cycle when the dialog closes.
        let panel = Rc::clone(&panel);
        dialog.connect_closed(move |_| {
            panel.open.set(false);
            panel.live.borrow_mut().clear();
            panel.rows.borrow_mut().clear();
        });
    }
    {
        let panel = Rc::clone(&panel);
        glib::timeout_add_local(REFRESH, move || {
            if !panel.open.get() {
                return glib::ControlFlow::Break;
            }
            panel.refresh();
            glib::ControlFlow::Continue
        });
    }
    panel.refresh();
    dialog.present(Some(&ui.window));
}

impl Panel {
    /// Reads the state file off the UI thread; at most one read at a time.
    fn refresh(self: &Rc<Self>) {
        if self.in_flight.replace(true) {
            return;
        }
        let (entry, panel) = (self.entry.clone(), Rc::clone(self));
        self.ui.background(
            move |l| l.cheat_state(&entry),
            move |_, state| {
                panel.in_flight.set(false);
                if panel.open.get() {
                    panel.show(state);
                }
            },
        );
    }

    fn show(self: &Rc<Self>, state: Option<CeState>) {
        let Some(state) = state else {
            // Windows briefly removes state.tsv during replacement. Pause at
            // once, but only announce a disconnect after two missed reads.
            if self.connected_once.get() && !self.group.is_sensitive() {
                self.title.set_subtitle("");
                self.content.set_visible_child_name("disconnected");
            }
            self.group.set_sensitive(false);
            return;
        };
        self.connected_once.set(true);
        self.content.set_visible_child_name("controls");
        self.group.set_sensitive(true);
        if state.ack < self.last_ack.get() {
            // A new Cheat Engine run: its sequence numbers start again.
            self.history_warning.set_visible(false);
            self.errors_seen.set(0);
            self.sent.borrow_mut().clear();
        }
        self.last_ack.set(state.ack);
        self.pending.borrow_mut().settle(state.ack, Instant::now());
        let subtitle = match (state.pid, state.process.as_str()) {
            (0, _) => tr!("cheatsNotAttached"),
            (pid, "") => tr!("attachedTo", process = format!("PID {pid}")),
            (_, name) => tr!("attachedTo", process = name),
        };
        self.title.set_subtitle(&subtitle);
        let shape = state.shape();
        if *self.shape.borrow() != shape {
            self.rebuild(&state, shape);
        }
        self.update(&state);
        self.report_errors(&state);
    }

    fn rebuild(self: &Rc<Self>, state: &CeState, shape: Shape) {
        for row in self.rows.borrow_mut().drain(..) {
            self.group.remove(&row);
        }
        self.live.borrow_mut().clear();
        let rows: Vec<gtk::Widget> = state
            .children(None)
            .map(|record| self.row(state, record))
            .collect();
        for row in &rows {
            self.group.add(row);
        }
        *self.rows.borrow_mut() = rows;
        *self.shape.borrow_mut() = shape;
    }

    fn row(self: &Rc<Self>, state: &CeState, record: &CeRecord) -> gtk::Widget {
        let id = record.id;
        let children: Vec<&CeRecord> = state.children(Some(id)).collect();
        if record.kind == RecordKind::Group || !children.is_empty() {
            let row = adw::ExpanderRow::builder()
                .title(&record.description)
                .use_markup(false)
                .build();
            if record.kind == RecordKind::Script {
                row.set_show_enable_switch(true);
                let panel = Rc::clone(self);
                row.connect_enable_expansion_notify(move |r| {
                    panel.switch(id, r.enables_expansion());
                });
                self.live
                    .borrow_mut()
                    .insert(id, Live::Expander(row.clone()));
            }
            for child in children {
                row.add_row(&self.row(state, child));
            }
            return row.upcast();
        }
        if record.kind == RecordKind::Script {
            let row = adw::SwitchRow::builder()
                .title(&record.description)
                .use_markup(false)
                .build();
            let panel = Rc::clone(self);
            row.connect_active_notify(move |r| panel.switch(id, r.is_active()));
            self.live.borrow_mut().insert(id, Live::Switch(row.clone()));
            return row.upcast();
        }
        let freeze = gtk::Switch::builder()
            .valign(gtk::Align::Center)
            .tooltip_text(tr!("freeze"))
            .build();
        {
            let panel = Rc::clone(self);
            freeze.connect_active_notify(move |s| panel.switch(id, s.is_active()));
        }
        if !record.options.is_empty() {
            let labels: Vec<&str> = record.options.iter().map(|(_, l)| l.as_str()).collect();
            let values: Vec<String> = record.options.iter().map(|(v, _)| v.clone()).collect();
            let row = adw::ComboRow::builder()
                .title(&record.description)
                .use_markup(false)
                .model(&gtk::StringList::new(&labels))
                .build();
            row.add_suffix(&freeze);
            {
                let (panel, values) = (Rc::clone(self), values.clone());
                row.connect_selected_notify(move |r| {
                    if let Some(value) = values.get(r.selected() as usize) {
                        panel.send(id, Command::Set(id, value.clone()));
                    }
                });
            }
            self.live.borrow_mut().insert(
                id,
                Live::Choice {
                    row: row.clone(),
                    freeze,
                    values,
                },
            );
            return row.upcast();
        }
        let row = adw::ActionRow::builder()
            .title(&record.description)
            .use_markup(false)
            .build();
        let input = gtk::Entry::builder()
            .placeholder_text(tr!("setValue"))
            .width_chars(8)
            .valign(gtk::Align::Center)
            .build();
        input.update_property(&[gtk::accessible::Property::Label(&tr!("setValue"))]);
        let apply = gtk::Button::builder()
            .icon_name("object-select-symbolic")
            .tooltip_text(tr!("setValue"))
            .valign(gtk::Align::Center)
            .build();
        apply.add_css_class("flat");
        let submit: Rc<dyn Fn()> = {
            let (panel, input) = (Rc::clone(self), input.clone());
            Rc::new(move || {
                let text = input.text().trim().to_owned();
                if !text.is_empty() {
                    panel.send(id, Command::Set(id, text));
                    input.set_text("");
                }
            })
        };
        {
            let submit = Rc::clone(&submit);
            input.connect_activate(move |_| submit());
        }
        apply.connect_clicked(move |_| submit());
        row.add_suffix(&input);
        row.add_suffix(&apply);
        row.add_suffix(&freeze);
        self.live.borrow_mut().insert(
            id,
            Live::Value {
                row: row.clone(),
                freeze,
            },
        );
        row.upcast()
    }

    /// Applies the companion's state to the widgets without echoing commands
    /// back. Rows with an unacknowledged command keep the user's choice.
    fn update(&self, state: &CeState) {
        self.updating.set(true);
        let live = self.live.borrow();
        let pending = self.pending.borrow();
        for record in &state.records {
            let waits = pending.waits(record.id);
            match live.get(&record.id) {
                Some(Live::Switch(row)) if !waits => row.set_active(record.active),
                Some(Live::Expander(row)) if !waits => row.set_enable_expansion(record.active),
                Some(Live::Value { row, freeze }) => {
                    row.set_subtitle(&record.value);
                    if !waits {
                        freeze.set_active(record.active);
                    }
                }
                Some(Live::Choice {
                    row,
                    freeze,
                    values,
                }) if !waits => {
                    if let Some(i) = values.iter().position(|v| *v == record.value) {
                        row.set_selected(i as u32);
                    }
                    freeze.set_active(record.active);
                }
                _ => {}
            }
        }
        self.updating.set(false);
    }

    fn switch(self: &Rc<Self>, id: u32, on: bool) {
        self.send(
            id,
            if on {
                Command::On(id)
            } else {
                Command::Off(id)
            },
        );
    }

    fn send(self: &Rc<Self>, id: u32, command: Command) {
        if self.updating.get() || !self.open.get() || !self.group.is_sensitive() {
            return;
        }
        let (entry, panel) = (self.entry.clone(), Rc::clone(self));
        let name = self.description(id);
        self.ui.background(
            move |l| l.send_cheat(&entry, &command),
            move |ui, result| match result {
                Ok(seq) => {
                    panel.history_warning.set_visible(false);
                    panel.pending.borrow_mut().sent(id, seq, Instant::now());
                    panel.sent.borrow_mut().insert(seq, name);
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotConnected => {
                    ui.toast(&tr!("cheatsDisconnected"), 4);
                }
                Err(e) if e.kind() == std::io::ErrorKind::InvalidData => {
                    panel.history_warning.set_visible(true);
                }
                Err(e) => ui.toast(&e.to_string(), 4),
            },
        );
    }

    fn description(&self, id: u32) -> String {
        match self.live.borrow().get(&id) {
            Some(Live::Switch(r)) => r.title().to_string(),
            Some(Live::Expander(r)) => r.title().to_string(),
            Some(Live::Value { row, .. }) => row.title().to_string(),
            Some(Live::Choice { row, .. }) => row.title().to_string(),
            None => id.to_string(),
        }
    }

    /// One toast per new failed command, named by the entry it was for.
    fn report_errors(&self, state: &CeState) {
        let seen = self.errors_seen.get();
        for (seq, message) in state.errors.iter().filter(|(seq, _)| *seq > seen) {
            let sent = self.sent.borrow();
            let name = sent.get(seq).map_or("?", String::as_str);
            self.ui.toast(
                &tr!("cheatFailed", name = name, error = message.as_str()),
                5,
            );
        }
        if let Some((max, _)) = state.errors.iter().max_by_key(|(seq, _)| *seq) {
            self.errors_seen.set(seen.max(*max));
        }
    }
}
