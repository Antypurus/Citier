use std::collections::HashMap;

use crate::wowdb::tables::encounter_section::{EncounterSectionType, JournalEncounterSection, JournalEncounterSectionList};

// Pretty printing (`Display`) lives in its own file. As a child module it can still read the
// private fields below.
mod display;

/* Types */

#[derive(Debug)]
pub struct EncounterMechanicsTree {
    roots: Vec<EncounterMechanicsNode>,
}

#[derive(Debug)]
pub struct EncounterMechanicsNode {
    section_id: u64,
    title: String,
    spell_id: u64,
    node: EncounterMechanic,
    children: Vec<EncounterMechanicsNode>,
}

#[derive(Debug)]
pub enum EncounterMechanic {
    Header { description: String },
    Overview,
    Creature,
    Ability,
    Unknown,
}

/* Inherent impls */

impl EncounterMechanicsTree {
    /// Builds the mechanics tree for one encounter, taking ownership of the sections so their
    /// data (strings etc.) can be moved into the tree instead of copied.
    ///
    /// The tree is built from `parent_id`, because that is the one link every section has.
    /// The `first_child_id` / `next_sibling_id` chains are sometimes broken in the data
    /// (e.g. The Coiled Altar has a section whose parent's `first_child_id` is 0), and
    /// following them would silently drop those sections.
    pub fn from_section_list(sections: JournalEncounterSectionList) -> Self {
        // Group every section under its parent. Key 0 holds the top-level sections.
        // The map owns the sections now; `sections` is consumed by this loop.
        let mut children_by_parent: HashMap<u64, Vec<JournalEncounterSection>> = HashMap::new();
        for section in sections {
            children_by_parent.entry(section.parent_id).or_default().push(section);
        }
        // Journal order instead of HashMap order.
        for children in children_by_parent.values_mut() {
            children.sort_by_key(|section| section.order_index);
        }

        // `remove` hands back the owned Vec of children, so each section is moved into
        // exactly one node. That's why this closure needs `mut`: it changes the map.
        let mut build_children = |parent_id: u64| -> Vec<EncounterMechanicsNode> {
            return match children_by_parent.remove(&parent_id) {
                Some(children) => children.into_iter().map(EncounterMechanicsNode::from_section).collect(),
                None => Vec::new(),
            };
        };

        // Top-down walk: fill in a node's children completely, then queue them.
        let mut roots = build_children(0);
        let mut processing_queue: Vec<&mut EncounterMechanicsNode> = roots.iter_mut().collect();
        while let Some(node) = processing_queue.pop() {
            node.children = build_children(node.section_id);
            processing_queue.extend(node.children.iter_mut());
        }

        // Every connected section has been removed from the map, so whatever is left has a
        // parent chain that never reaches 0 (missing parent or a cycle). Report it so bad
        // data doesn't go unnoticed.
        let mut unconnected: Vec<u64> = children_by_parent.values().flatten().map(|section| section.id).collect();
        if !unconnected.is_empty() {
            unconnected.sort();
            eprintln!("{}:{}\t{} encounter section(s) are not connected to the tree: {:?}", file!(), line!(), unconnected.len(), unconnected);
        }

        return EncounterMechanicsTree {
            roots: roots,
        };
    }

    /// Total number of mechanics nodes across all roots.
    pub fn node_count(&self) -> usize {
        return self.roots.iter().map(|root| root.node_count()).sum();
    }
}

impl EncounterMechanicsNode {
    fn from_section(mut section: JournalEncounterSection) -> Self {
        // Move the title out first; the rest of `section` is then handed whole to
        // `EncounterMechanic::from`. `mem::take` leaves an empty String behind, which is fine
        // because we own `section` and it is dropped at the end of this function anyway.
        let title = std::mem::take(&mut section.section_name);
        return EncounterMechanicsNode {
            // Fields are evaluated top to bottom, so these copies happen before
            // `section` is moved on the `node:` line.
            section_id: section.id,
            title: title,
            spell_id: section.spell_id,
            node: EncounterMechanic::from(section),
            children: Vec::new(),
        };
    }

    /// Number of nodes in the subtree rooted at this node, including itself.
    pub fn node_count(&self) -> usize {
        return 1 + self.children.iter().map(|child| child.node_count()).sum::<usize>();
    }
}

/* Trait impls */

impl From<JournalEncounterSection> for EncounterMechanic {
    /// Picks the variant from the section's type and moves whatever data that variant needs
    /// out of the section. We own `section`, so moving its fields out is allowed.
    fn from(section: JournalEncounterSection) -> Self {
        return match section.section_type {
            EncounterSectionType::Root => EncounterMechanic::Header {
                description: section.section_description,
            },
            EncounterSectionType::Ability => EncounterMechanic::Ability,
            EncounterSectionType::Creature => EncounterMechanic::Creature,
            EncounterSectionType::Overview => EncounterMechanic::Overview,
            EncounterSectionType::Unknown => EncounterMechanic::Unknown,
        };
    }
}
