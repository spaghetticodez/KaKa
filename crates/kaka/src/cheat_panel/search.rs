use std::collections::{HashMap, HashSet};

use gtk::glib;
use kaka_core::ce_state::Shape;

#[derive(Default)]
pub(super) struct Tree(pub Vec<Node>);

pub(super) struct Node {
    pub id: u32,
    pub source: usize,
    pub parent: Option<usize>,
    pub branch: bool,
    folded: glib::GString,
}

impl Tree {
    // Preorder lets us build rows and propagate matches without recursive walks.
    pub fn new(shape: &Shape) -> Option<Self> {
        let mut children = HashMap::<_, Vec<usize>>::new();
        let mut ids = HashSet::new();
        for (i, (id, parent, ..)) in shape.iter().enumerate() {
            if !ids.insert(*id) {
                return None;
            }
            children.entry(*parent).or_default().push(i);
        }
        let mut nodes = Vec::with_capacity(shape.len());
        let mut stack: Vec<_> = children
            .remove(&None)
            .unwrap_or_default()
            .into_iter()
            .rev()
            .map(|i| (i, None))
            .collect();
        while let Some((source, parent)) = stack.pop() {
            let (id, _, _, name, _) = &shape[source];
            let next = children.get(&Some(*id));
            let index = nodes.len();
            nodes.push(Node {
                id: *id,
                source,
                parent,
                branch: next.is_some(),
                folded: glib::casefold(name),
            });
            if let Some(next) = next {
                stack.extend(next.iter().rev().map(|&i| (i, Some(index))));
            }
        }
        // With unique IDs, cycles and missing parents are unreachable from the roots.
        (nodes.len() == shape.len()).then_some(Self(nodes))
    }

    pub fn path(&self, shape: &Shape, parent: usize, mut hit: usize) -> String {
        let mut names = Vec::new();
        while hit != parent {
            let node = &self.0[hit];
            names.push(shape[node.source].3.as_str());
            let Some(p) = node.parent else { break };
            hit = p;
        }
        names.reverse();
        names.join(" › ")
    }

    // Per row: hidden, or the index to reveal (self or a matching descendant).
    pub fn filter(&self, query: &str) -> Vec<Option<usize>> {
        let query = glib::casefold(query.trim());
        let mut visible = vec![None; self.0.len()];
        for (i, node) in self.0.iter().enumerate() {
            if node.parent.is_some_and(|p| visible[p].is_some())
                || node.folded.contains(query.as_str())
            {
                visible[i] = Some(i);
            }
        }
        // Only add ancestors after descending, or a hit also shows its siblings.
        for (i, node) in self.0.iter().enumerate().rev() {
            if let (Some(hit), Some(parent)) = (visible[i], node.parent)
                && visible[parent] != Some(parent)
            {
                visible[parent] = Some(hit);
            }
        }
        visible
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kaka_core::ce_state::parse_state;

    #[test]
    fn invalid_links_never_build_actionable_rows() {
        for links in [
            [(1, None), (1, Some(1))],
            [(1, Some(2)), (2, Some(1))],
            [(1, None), (2, Some(3))],
        ] {
            let shape = links
                .into_iter()
                .map(|(id, parent)| {
                    (
                        id,
                        parent,
                        kaka_core::ce_state::RecordKind::Group,
                        String::new(),
                        vec![],
                    )
                })
                .collect();
            assert!(Tree::new(&shape).is_none());
        }
    }

    #[test]
    fn inactive_parent_can_describe_the_first_matching_path() {
        let shape = (0u32..1000)
            .map(|id| {
                (
                    id,
                    id.checked_sub(1),
                    kaka_core::ce_state::RecordKind::Group,
                    format!("Level {id}"),
                    vec![],
                )
            })
            .collect();
        let tree = Tree::new(&shape).unwrap();
        let hits = tree.filter("level 999");
        assert_eq!(hits.len(), 1000);
        assert_eq!(
            tree.path(&shape, 997, hits[997].unwrap()),
            "Level 998 › Level 999"
        );
    }

    #[test]
    fn matching_leaves_keep_only_their_ancestor_paths() {
        let state = parse_state(concat!(
            "KAKA-CE 1\nack\t0\n",
            "rec\t3\t2\t2\t0\t0\t987\tStraße 夜\n",
            "rec\t1\t-1\t14\t0\t1\t\tPlayer\n",
            "rec\t2\t1\t14\t0\t1\t\tInventory\n",
            "rec\t4\t2\t2\t0\t0\t\tGold\n",
            "rec\t5\t-1\t11\t0\t0\t\tVehicle\n",
            "rec\t6\t5\t2\t0\t0\t\tStraße 夜\nEND\n"
        ))
        .unwrap();
        let tree = Tree::new(&state.shape()).unwrap();
        let visible = |query| {
            tree.filter(query)
                .into_iter()
                .enumerate()
                .filter_map(|(i, hit)| hit.map(|_| tree.0[i].id))
                .collect::<Vec<_>>()
        };
        assert_eq!(visible("  STRASSE "), [1, 2, 3, 5, 6]);
        assert_eq!(visible("夜"), [1, 2, 3, 5, 6]);
        assert_eq!(visible("inventory"), [1, 2, 3, 4]);
        assert_eq!(visible("gold"), [1, 2, 4]);
        assert_eq!(visible("  "), [1, 2, 3, 4, 5, 6]);
        assert!(visible("987").is_empty());
        assert!(visible("3").is_empty());
    }
}
