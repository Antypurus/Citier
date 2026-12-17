use std::collections::{HashMap, HashSet};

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
    Header,
    Overview,
    Creature,
    Ability,
    Unknown,
}

/* Inherent impls */

impl EncounterMechanicsTree {
    /// Builds the mechanics tree for one encounter.
    ///
    /// The tree is built from `parent_id`, because that is the one link every section has.
    /// The `first_child_id` / `next_sibling_id` chains are sometimes broken in the data
    /// (e.g. The Coiled Altar has a section whose parent's `first_child_id` is 0), and
    /// following them would silently drop those sections.
    pub fn from_section_list(sections: &JournalEncounterSectionList) -> Self {
        // Group every section under its parent. Key 0 holds the top-level sections.
        let mut children_by_parent: HashMap<u64, Vec<&JournalEncounterSection>> = HashMap::new();
        for section in sections {
            children_by_parent.entry(section.parent_id).or_default().push(section);
        }
        // Journal order instead of HashMap order.
        for children in children_by_parent.values_mut() {
            children.sort_by_key(|section| section.order_index);
        }

        let build_children = |parent_id: u64| -> Vec<EncounterMechanicsNode> {
            return match children_by_parent.get(&parent_id) {
                Some(children) => children.iter().map(|section| EncounterMechanicsNode::from_section(section)).collect(),
                None => Vec::new(),
            };
        };

        // Top-down walk: fill in a node's children completely, then queue them.
        let mut roots = build_children(0);
        let mut visited: HashSet<u64> = HashSet::new();
        let mut processing_queue: Vec<&mut EncounterMechanicsNode> = roots.iter_mut().collect();
        while let Some(node) = processing_queue.pop() {
            visited.insert(node.section_id);
            node.children = build_children(node.section_id);
            processing_queue.extend(node.children.iter_mut());
        }

        // Anything not visited has a parent chain that never reaches 0
        // (missing parent or a cycle). Report it so bad data doesn't go unnoticed.
        let mut unvisited: Vec<u64> = sections.section_id_map.keys().filter(|id| !visited.contains(id)).copied().collect();
        if !unvisited.is_empty() {
            unvisited.sort();
            eprintln!("{}:{}\t{} encounter section(s) are not connected to the tree: {:?}", file!(), line!(), unvisited.len(), unvisited);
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
    fn from_section(section: &JournalEncounterSection) -> Self {
        return EncounterMechanicsNode {
            section_id: section.id,
            title: section.section_name.clone(),
            spell_id: section.spell_id,
            node: EncounterMechanic::from(&section.section_type),
            children: Vec::new(),
        };
    }

    /// Number of nodes in the subtree rooted at this node, including itself.
    pub fn node_count(&self) -> usize {
        return 1 + self.children.iter().map(|child| child.node_count()).sum::<usize>();
    }
}

/* Trait impls */

impl From<&EncounterSectionType> for EncounterMechanic {
    fn from(section_type: &EncounterSectionType) -> Self {
        return match section_type {
            EncounterSectionType::Root => EncounterMechanic::Header,
            EncounterSectionType::Ability => EncounterMechanic::Ability,
            EncounterSectionType::Creature => EncounterMechanic::Creature,
            EncounterSectionType::Overview => EncounterMechanic::Overview,
            EncounterSectionType::Unknown => EncounterMechanic::Unknown,
        };
    }
}
