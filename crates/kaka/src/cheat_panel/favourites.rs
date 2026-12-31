//! Local bookmarks only. No command, value or activation state is persisted.
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::rc::Rc;

use adw::prelude::*;
use kaka_core::ce_state::Shape;
use kaka_core::storage::{Favourite, Favourites, LocalStorage};

use super::{Panel, Tree};
use crate::tr;

pub(super) struct Stars {
    pub toggle: gtk::ToggleButton,
    pub warning: adw::Banner,
    saved: RefCell<Favourites>,
    busy: Cell<bool>,
    rows: RefCell<Vec<(Option<Favourite>, gtk::ToggleButton)>>,
}

impl Stars {
    pub fn new() -> Self {
        let label = tr!("favourites");
        let toggle = gtk::ToggleButton::builder()
            .icon_name("starred-symbolic")
            .tooltip_text(&label)
            .sensitive(false)
            .valign(gtk::Align::Center)
            .build();
        toggle.update_property(&[gtk::accessible::Property::Label(&label)]);
        let warning = adw::Banner::new("");
        warning.set_use_markup(false);
        warning.set_visible(false);
        warning.set_revealed(true);
        Self {
            toggle,
            warning,
            saved: RefCell::default(),
            busy: Cell::new(false),
            rows: RefCell::default(),
        }
    }

    pub fn clear(&self) {
        self.rows.borrow_mut().clear();
    }

    pub fn empty(&self) -> bool {
        self.saved.borrow().is_empty()
    }

    pub fn mask(&self, tree: &Tree) -> Vec<bool> {
        let rows = self.rows.borrow();
        let mut mask = vec![false; tree.0.len()];
        for (i, node) in tree.0.iter().enumerate() {
            mask[i] = rows[i].1.is_active() || node.parent.is_some_and(|p| mask[p]);
        }
        mask
    }

    fn sync(&self) {
        let saved = self.saved.borrow();
        let mut missing = saved.clone();
        for (key, button) in self.rows.borrow().iter() {
            let on = key.as_ref().is_some_and(|k| missing.remove(k));
            button.set_active(on);
            button.set_icon_name(if on {
                "starred-symbolic"
            } else {
                "non-starred-symbolic"
            });
            button.set_sensitive(key.is_some() && !self.busy.get() && self.toggle.is_sensitive());
        }
        self.warning
            .set_visible(!missing.is_empty() && !self.rows.borrow().is_empty());
        if !missing.is_empty() {
            let names = missing
                .iter()
                .map(|path| {
                    path.iter()
                        .map(|(_, name)| name.as_str())
                        .collect::<Vec<_>>()
                        .join(" › ")
                })
                .collect::<Vec<_>>()
                .join(", ");
            self.warning
                .set_title(&tr!("missingFavourites", names = names.as_str()));
        }
    }
}

// A structured path avoids collisions even when labels contain separators.
fn keys(tree: &Tree, shape: &Shape) -> Vec<Option<Favourite>> {
    let mut paths: Vec<Favourite> = Vec::new();
    for node in &tree.0 {
        let mut path = node.parent.map(|p| paths[p].clone()).unwrap_or_default();
        let (_, _, kind, name, _) = &shape[node.source];
        path.push((*kind, name.clone()));
        paths.push(path);
    }
    let mut counts = BTreeMap::new();
    for path in &paths {
        *counts.entry(path).or_insert(0) += 1;
    }
    let unique: Vec<_> = paths.iter().map(|key| counts[key] == 1).collect();
    paths
        .into_iter()
        .zip(unique)
        .map(|(key, unique)| unique.then_some(key))
        .collect()
}

impl Panel {
    pub(super) fn load_stars(self: &Rc<Self>, change: Option<(Favourite, bool)>) {
        let stars = &self.stars;
        if stars.busy.replace(true) {
            return;
        }
        stars.sync();
        let table = self.entry.table_path.clone();
        let panel = Rc::clone(self);
        self.ui.background(
            move |_| LocalStorage::from_env().favourites(&table, change),
            move |ui, result| {
                if !panel.open.get() {
                    return;
                }
                let stars = &panel.stars;
                stars.busy.set(false);
                match result {
                    Ok(saved) => {
                        stars.saved.replace(saved);
                        stars.toggle.set_sensitive(true);
                    }
                    Err(_) => ui.toast(&tr!("favouritesError"), 5),
                }
                stars.sync();
                panel.filter();
            },
        );
    }

    pub(super) fn build_stars(self: &Rc<Self>, tree: &Tree, shape: &Shape) {
        for (i, key) in keys(tree, shape).into_iter().enumerate() {
            let name = &shape[tree.0[i].source].3;
            let label = tr!("favouriteRow", name = name.as_str());
            let button = gtk::ToggleButton::builder()
                .valign(gtk::Align::Center)
                .build();
            button.add_css_class("flat");
            button.update_property(&[gtk::accessible::Property::Label(&label)]);
            if let Some(key) = key.clone() {
                button.set_tooltip_text(Some(&label));
                let weak = Rc::downgrade(self);
                button.connect_clicked(move |b| {
                    if let Some(panel) = weak.upgrade()
                        && panel.open.get()
                    {
                        panel.load_stars(Some((key.clone(), b.is_active())));
                    }
                });
            } else {
                button.set_tooltip_text(Some(&tr!("ambiguousFavourite")));
            }
            let rows = self.rows.borrow();
            // ExpanderRow and ActionRow both support prefixes — every row is
            // now one of those (SwitchRow/ComboRow, which had no prefix API,
            // were replaced).
            if let Some(row) = rows[i].downcast_ref::<adw::ExpanderRow>() {
                row.add_prefix(&button);
            } else if let Some(row) = rows[i].downcast_ref::<adw::ActionRow>() {
                row.add_prefix(&button);
            }
            self.stars.rows.borrow_mut().push((key, button));
        }
        self.stars.sync();
    }
}
