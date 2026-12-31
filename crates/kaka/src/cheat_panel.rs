//! "Cheats": a trainer-style panel for a table entry, driven by KaKa's Cheat
//! Engine companion (`kaka_core::ce_state`). Every text comes from the table,
//! so no row interprets Pango markup.

mod favourites;
mod search;

use favourites::Stars;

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
use search::Tree;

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
    search: gtk::SearchEntry,
    active_toggle: gtk::ToggleButton,
    stars: Stars,
    expand_all: gtk::Button,
    collapse_all: gtk::Button,
    counter: gtk::Label,
    tree: RefCell<Option<Tree>>,
    before_search: RefCell<HashMap<u32, bool>>,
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

fn expansion_button(icon: &str, label: &str) -> gtk::Button {
    let button = gtk::Button::builder()
        .icon_name(icon)
        .tooltip_text(label)
        .valign(gtk::Align::Center)
        .sensitive(false)
        .build();
    button.add_css_class("flat");
    button.update_property(&[gtk::accessible::Property::Label(label)]);
    button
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
    for (name, title) in [
        ("empty", tr!("emptyCheats")),
        ("missing", tr!("noMatchingCheats")),
        ("invalid", tr!("invalidCheatTree")),
        ("noactive", tr!("noActiveCheats")),
        ("nostars", tr!("noFavourites")),
    ] {
        let status = adw::StatusPage::builder().title(title).build();
        content.add_named(&status, Some(name));
    }
    let disconnected = adw::StatusPage::builder()
        .icon_name("dialog-warning-symbolic")
        .title(tr!("cheatsDisconnected"))
        .build();
    content.add_named(&disconnected, Some("disconnected"));
    let toolbar = adw::ToolbarView::new();
    toolbar.add_top_bar(&header);
    let hint = tr!("searchCheats");
    let search = gtk::SearchEntry::builder()
        .placeholder_text(&hint)
        .hexpand(true)
        .build();
    search.update_property(&[gtk::accessible::Property::Label(&hint)]);
    search.set_tooltip_text(Some(&format!("{hint} (Ctrl+F)")));
    let active_toggle = gtk::ToggleButton::builder()
        .label(tr!("activeOnly"))
        .valign(gtk::Align::Center)
        .build();
    let counter = gtk::Label::builder().valign(gtk::Align::Center).build();
    counter.add_css_class("dim-label");
    let expand_all = expansion_button("pan-down-symbolic", &tr!("expandAll"));
    let collapse_all = expansion_button("pan-up-symbolic", &tr!("collapseAll"));
    let bar = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(8)
        .margin_start(12)
        .margin_end(12)
        .margin_bottom(8)
        .build();
    bar.append(&search);
    bar.append(&expand_all);
    bar.append(&collapse_all);
    let stars = Stars::new();
    bar.append(&stars.toggle);
    bar.append(&active_toggle);
    bar.append(&counter);
    toolbar.add_top_bar(&bar);
    toolbar.add_top_bar(&stars.warning);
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
        search: search.clone(),
        stars,
        active_toggle: active_toggle.clone(),
        expand_all: expand_all.clone(),
        collapse_all: collapse_all.clone(),
        counter: counter.clone(),
        tree: RefCell::new(Some(Tree::default())),
        before_search: RefCell::default(),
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
    let weak = Rc::downgrade(&panel);
    panel.load_stars(None);
    let weak_star = weak.clone();
    panel.stars.toggle.connect_toggled(move |_| {
        if let Some(panel) = weak_star.upgrade()
            && panel.open.get()
        {
            panel.filter();
        }
    });
    let weak_toggle = weak.clone();
    let weak_expand = weak.clone();
    let weak_collapse = weak.clone();
    search.connect_changed(move |_| {
        if let Some(panel) = weak.upgrade()
            && panel.open.get()
        {
            panel.filter();
        }
    });
    active_toggle.connect_toggled(move |_| {
        if let Some(panel) = weak_toggle.upgrade()
            && panel.open.get()
        {
            panel.filter();
        }
    });
    expand_all.connect_clicked(move |_| {
        if let Some(panel) = weak_expand.upgrade()
            && panel.open.get()
        {
            panel.set_expansion(true);
        }
    });
    collapse_all.connect_clicked(move |_| {
        if let Some(panel) = weak_collapse.upgrade()
            && panel.open.get()
        {
            panel.set_expansion(false);
        }
    });
    let keys = gtk::EventControllerKey::new();
    let weak_dialog = dialog.downgrade();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    keys.connect_key_pressed(move |_, key, _, mods| {
        use gtk::gdk::{Key, ModifierType};
        if key == Key::f && mods.contains(ModifierType::CONTROL_MASK) {
            search.grab_focus();
            search.select_region(0, -1);
        } else if key == Key::Escape {
            if !search.text().is_empty() {
                search.set_text("");
            } else if let Some(dialog) = weak_dialog.upgrade() {
                dialog.close();
            }
        } else {
            return glib::Propagation::Proceed;
        }
        glib::Propagation::Stop
    });
    dialog.add_controller(keys);
    {
        let panel = Rc::clone(&panel);
        dialog.connect_closed(move |_| {
            panel.open.set(false);
            panel.clear_rows();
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
            self.expand_all.set_sensitive(false);
            self.collapse_all.set_sensitive(false);
            self.set_counter(&[]);
            return;
        };
        let resumed = !self.connected_once.replace(true) || !self.group.is_sensitive();
        self.group.set_sensitive(true);
        self.expand_all.set_sensitive(true);
        self.collapse_all.set_sensitive(true);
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
        let changed = *self.shape.borrow() != shape;
        if changed {
            self.rebuild(&state, shape);
        }
        let expansion_changed = self.update(&state);
        // Active states change on their own (one-shot scripts switch off after
        // they run), so re-filter on every poll while the view is on.
        if changed || resumed || expansion_changed || self.active_toggle.is_active() {
            self.filter();
        }
        let mask = self
            .tree
            .borrow()
            .as_ref()
            .map(|tree| self.active_mask(tree))
            .unwrap_or_default();
        self.set_counter(&mask);
        self.report_errors(&state);
    }

    fn filter(&self) {
        if !self.connected_once.get() || !self.group.is_sensitive() {
            return;
        }
        let tree = self.tree.borrow();
        let Some(tree) = tree.as_ref() else {
            self.content.set_visible_child_name("invalid");
            return;
        };
        let query = self.search.text();
        let favourites = self.stars.toggle.is_active();
        let searching = favourites || !query.trim().is_empty();
        let active_only = self.active_toggle.is_active();
        let mut mask = active_only.then(|| self.active_mask(tree));
        let active_count = mask.iter().flatten().filter(|on| **on).count();
        if favourites {
            let mut starred = self.stars.mask(tree);
            if let Some(active) = mask {
                for (star, on) in starred.iter_mut().zip(active) {
                    *star &= on;
                }
            }
            mask = Some(starred);
        }
        let hits = tree.filter(&query, mask.as_deref());
        let rows = self.rows.borrow();
        let mut saved = self.before_search.borrow_mut();
        self.updating.set(true);
        for (i, (node, row)) in tree.0.iter().zip(rows.iter()).enumerate() {
            let hit = hits[i];
            row.set_visible(hit.is_some());
            let Some(expander) = row.downcast_ref::<adw::ExpanderRow>() else {
                continue;
            };
            // Only expanded is presentation. Changing enable-expansion sends a command.
            let mut subtitle = String::new();
            if searching {
                saved
                    .entry(node.id)
                    .or_insert_with(|| expander.is_expanded());
                if let Some(target) = hit {
                    if expander.enables_expansion() {
                        expander.set_expanded(true);
                    } else if target != i {
                        let path = tree.path(&self.shape.borrow(), i, target);
                        subtitle = tr!("inactiveCheatPath", path = path.as_str());
                    }
                }
            } else if let Some(expanded) = saved.remove(&node.id)
                && expander.enables_expansion()
            {
                expander.set_expanded(expanded);
            }
            expander.set_subtitle(&subtitle);
        }
        self.updating.set(false);
        self.content.set_visible_child_name(if rows.is_empty() {
            "empty"
        } else if favourites && self.stars.empty() {
            "nostars"
        } else if active_only && active_count == 0 {
            "noactive"
        } else if hits.iter().all(Option::is_none) {
            "missing"
        } else {
            "controls"
        });
    }

    /// Opens or closes every group that is allowed to. Never touches a switch.
    fn set_expansion(&self, open: bool) {
        if !self.connected_once.get() || !self.group.is_sensitive() {
            return;
        }
        let tree = self.tree.borrow();
        let Some(tree) = tree.as_ref() else {
            return;
        };
        let rows = self.rows.borrow();
        let mut saved = self.before_search.borrow_mut();
        self.updating.set(true);
        for (node, row) in tree.0.iter().zip(rows.iter()) {
            let Some(expander) = row.downcast_ref::<adw::ExpanderRow>() else {
                continue;
            };
            let Some(expanded) = search::presented_expanded(expander.enables_expansion(), open)
            else {
                continue;
            };
            expander.set_expanded(expanded);
            if let Some(slot) = saved.get_mut(&node.id) {
                *slot = expanded;
            }
        }
        self.updating.set(false);
    }

    /// Effective on/off state per row, read from the widgets so a pending
    /// command keeps the user's choice. Rows without a switch (plain groups)
    /// are never on.
    fn active_mask(&self, tree: &Tree) -> Vec<bool> {
        let live = self.live.borrow();
        tree.0
            .iter()
            .map(|node| match live.get(&node.id) {
                Some(Live::Switch(row)) => row.is_active(),
                Some(Live::Expander(row)) => {
                    // Only script groups carry a switch; a plain group reports
                    // enables_expansion() == true but is never "on".
                    row.shows_enable_switch() && row.enables_expansion()
                }
                Some(Live::Value { freeze, .. }) | Some(Live::Choice { freeze, .. }) => {
                    freeze.is_active()
                }
                None => false,
            })
            .collect()
    }

    /// "N active" beside the toggle; empty while no valid table is shown.
    fn set_counter(&self, mask: &[bool]) {
        let text = if mask.is_empty() {
            String::new()
        } else {
            let count = mask.iter().filter(|on| **on).count();
            tr!("activeCount", count = count.to_string())
        };
        if self.counter.text().as_str() != text {
            self.counter.set_text(&text);
        }
    }

    fn clear_rows(&self) {
        // Detach roots as well: row callbacks hold the panel, which owns the group.
        if let Some(tree) = self.tree.borrow().as_ref() {
            for (node, row) in tree.0.iter().zip(self.rows.borrow().iter()) {
                if node.parent.is_none() {
                    self.group.remove(row);
                }
            }
        }
        self.stars.clear();
        self.rows.borrow_mut().clear();
        self.live.borrow_mut().clear();
    }

    fn rebuild(self: &Rc<Self>, state: &CeState, shape: Shape) {
        self.updating.set(true);
        self.clear_rows();
        // Pending choices lived in the discarded widgets. Initialise their
        // replacements from the new snapshot, not the widgets' default values.
        self.pending.take();
        let tree = Tree::new(&shape);
        // A shape change may remove groups while the search is active.
        let mut saved = self.before_search.take();
        if let Some(tree) = &tree {
            let mut rows = self.rows.borrow_mut();
            for node in &tree.0 {
                let row = self.row(&state.records[node.source], node.branch);
                if let Some(expanded) = saved.remove(&node.id) {
                    self.before_search.borrow_mut().insert(node.id, expanded);
                }
                if let Some(parent) = node.parent {
                    rows[parent]
                        .downcast_ref::<adw::ExpanderRow>()
                        .unwrap()
                        .add_row(&row);
                } else {
                    self.group.add(&row);
                }
                rows.push(row);
            }
            drop(rows);
            self.build_stars(tree, &shape);
        }
        *self.tree.borrow_mut() = tree;
        *self.shape.borrow_mut() = shape;
        self.updating.set(false);
    }

    fn row(self: &Rc<Self>, record: &CeRecord, branch: bool) -> gtk::Widget {
        let id = record.id;
        if record.kind == RecordKind::Group || branch {
            let row = adw::ExpanderRow::builder()
                .title(&record.description)
                .use_markup(false)
                .build();
            if record.kind == RecordKind::Script {
                row.set_show_enable_switch(true);
                let panel = Rc::clone(self);
                row.connect_enable_expansion_notify(move |r| {
                    if panel.updating.get() || !panel.open.get() {
                        return;
                    }
                    panel.switch(id, r.enables_expansion());
                    // A deliberate toggle changes the row before the next snapshot.
                    if !panel.search.text().is_empty() || panel.stars.toggle.is_active() {
                        panel.filter();
                    }
                });
                self.live
                    .borrow_mut()
                    .insert(id, Live::Expander(row.clone()));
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
            let (panel, input) = (Rc::clone(self), input.downgrade());
            Rc::new(move || {
                let Some(input) = input.upgrade() else { return };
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
    fn update(&self, state: &CeState) -> bool {
        let mut changed = false;
        self.updating.set(true);
        let live = self.live.borrow();
        let pending = self.pending.borrow();
        for record in &state.records {
            let waits = pending.waits(record.id);
            match live.get(&record.id) {
                Some(Live::Switch(row)) if !waits => row.set_active(record.active),
                Some(Live::Expander(row)) if !waits && row.enables_expansion() != record.active => {
                    row.set_enable_expansion(record.active);
                    changed = true;
                }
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
        changed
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
