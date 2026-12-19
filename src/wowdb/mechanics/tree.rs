use std::collections::HashMap;

use crate::wowdb::{
    dbcon::WoWDB,
    tables::{
        encounter_section::{EncounterSectionType, JournalEncounterSection, JournalEncounterSectionList},
        spell::SpellData,
    },
};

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
    spell: Option<SpellData>,
    node: EncounterMechanic,
    children: Vec<EncounterMechanicsNode>,
}

#[derive(Debug)]
pub struct HeaderEncounterMechanic {
    pub description: String,
}

#[derive(Debug)]
pub struct OverviewEncounterMechanic {
    pub description: String,
}

#[derive(Debug)]
pub struct CreatureEncounterMechanic {
    pub description: String,
}

#[derive(Debug)]
pub struct AbilityEncounterMechanic {
    pub description: String,
}

#[derive(Debug)]
pub enum EncounterMechanic {
    Header(HeaderEncounterMechanic),
    Overview(OverviewEncounterMechanic),
    Creature(CreatureEncounterMechanic),
    Ability(AbilityEncounterMechanic),
    Unknown,
}

/// Every section of an encounter, grouped under the id of its parent section.
/// Key 0 holds the top-level sections (they have no parent).
/// The map owns the sections; building the tree moves them out of it.
type SectionsByParentId = HashMap<u64, Vec<JournalEncounterSection>>;

/// `parent_id` value that marks a section as top-level.
const NO_PARENT: u64 = 0;

/* Inherent impls */

impl EncounterMechanicsTree {
    /// Builds the mechanics tree for one encounter, taking ownership of the sections so their
    /// data (strings etc.) can be moved into the tree instead of copied.
    ///
    /// The tree is built from `parent_id`, because that is the one link every section has.
    /// The `first_child_id` / `next_sibling_id` chains are sometimes broken in the data
    /// (e.g. The Coiled Altar has a section whose parent's `first_child_id` is 0), and
    /// following them would silently drop those sections.
    pub fn from_section_list(sections: JournalEncounterSectionList, db: &WoWDB) -> Self {
        let mut sections_by_parent_id = Self::group_sections_by_parent_id(sections);

        // Top-down walk: fill in a node's children completely, then queue them.
        //
        // The queue holds `&mut` references into the tree. That is only allowed because a node's
        // `children` Vec is fully built before we take references into it, and is never pushed to
        // again afterwards (pushing could reallocate the Vec and invalidate those references).
        let mut roots: Vec<EncounterMechanicsNode> = Self::take_children_of(NO_PARENT, &mut sections_by_parent_id, db);

        let mut processing_queue: Vec<&mut EncounterMechanicsNode> = Vec::new();
        for root in roots.iter_mut() {
            processing_queue.push(root);
        }

        // `pop` moves the reference out of the queue, so the queue and `node` never both
        // point at the same node.
        while let Some(node) = processing_queue.pop() {
            node.children = Self::take_children_of(node.section_id, &mut sections_by_parent_id, db);

            for child in node.children.iter_mut() {
                processing_queue.push(child);
            }
        }

        Self::report_unconnected_sections(&sections_by_parent_id);

        return EncounterMechanicsTree {
            roots: roots,
        };
    }

    /// Total number of mechanics nodes across all roots.
    pub fn node_count(&self) -> usize {
        let mut count: usize = 0;
        for root in &self.roots {
            count += root.node_count();
        }
        return count;
    }

    /// Moves every section into a map keyed by its parent's id, with each group of siblings
    /// sorted into journal order (`order_index`) instead of the random order of the input HashMap.
    fn group_sections_by_parent_id(sections: JournalEncounterSectionList) -> SectionsByParentId {
        let mut sections_by_parent_id: SectionsByParentId = HashMap::new();

        // `sections` is consumed by this loop: each section is moved into the map.
        for section in sections {
            // `entry().or_default()` gets the sibling list for this parent, creating an empty one
            // the first time the parent is seen. One hash lookup instead of a get + insert.
            let siblings: &mut Vec<JournalEncounterSection> = sections_by_parent_id.entry(section.parent_id).or_default();
            siblings.push(section);
        }

        for siblings in sections_by_parent_id.values_mut() {
            siblings.sort_by_key(|section| section.order_index);
        }

        return sections_by_parent_id;
    }

    /// Removes the children of `parent_id` from the map and turns them into tree nodes
    /// (without their own children yet). Returns an empty Vec if the parent has no children.
    ///
    /// `remove` (not `get`) hands back the owned Vec, so each section is moved into exactly
    /// one node, and anything still left in the map afterwards was never reached.
    fn take_children_of(parent_id: u64, sections_by_parent_id: &mut SectionsByParentId, db: &WoWDB) -> Vec<EncounterMechanicsNode> {
        let child_sections: Vec<JournalEncounterSection> = match sections_by_parent_id.remove(&parent_id) {
            Some(child_sections) => child_sections,
            None => return Vec::new(),
        };

        let mut child_nodes: Vec<EncounterMechanicsNode> = Vec::with_capacity(child_sections.len());
        for section in child_sections {
            child_nodes.push(EncounterMechanicsNode::from_section(section, db));
        }
        return child_nodes;
    }

    fn report_unconnected_sections(sections_by_parent_id: &SectionsByParentId) {
        let mut unconnected_ids: Vec<u64> = Vec::new();
        for siblings in sections_by_parent_id.values() {
            for section in siblings {
                unconnected_ids.push(section.id);
            }
        }

        if unconnected_ids.is_empty() {
            return;
        }

        unconnected_ids.sort();
        eprintln!("{}:{}\t{} encounter section(s) are not connected to the tree: {:?}", file!(), line!(), unconnected_ids.len(), unconnected_ids);
    }
}

impl EncounterMechanicsNode {
    fn from_section(mut section: JournalEncounterSection, db: &WoWDB) -> Self {
        // Copy the plain number fields out first, while `section` is still whole.
        let section_id: u64 = section.id;
        let spell: Option<SpellData> = match section.spell_id {
            0 => None,
            _ => Some(SpellData::get_by_id(db, section.spell_id).expect("failed to get spell data")),
        };

        // Move the title out. `mem::take` leaves an empty String behind, which is fine because
        // we own `section` and it is dropped at the end of this function anyway.
        let title: String = std::mem::take(&mut section.section_name);

        // Hand the rest of the section (by value) to the mechanic, which moves out whatever
        // data its variant needs. `section` can't be used after this line.
        let mechanic: EncounterMechanic = EncounterMechanic::from(section);

        return EncounterMechanicsNode {
            section_id: section_id,
            title: title,
            spell: spell,
            node: mechanic,
            children: Vec::new(),
        };
    }

    /// Number of nodes in the subtree rooted at this node, including itself.
    pub fn node_count(&self) -> usize {
        let mut count: usize = 1; // this node
        for child in &self.children {
            count += child.node_count();
        }
        return count;
    }
}

/* Trait impls */

impl From<JournalEncounterSection> for EncounterMechanic {
    /// Picks the variant from the section's type and moves whatever data that variant needs
    /// out of the section. We own `section`, so moving its fields out is allowed.
    fn from(section: JournalEncounterSection) -> Self {
        return match section.section_type {
            EncounterSectionType::Root => EncounterMechanic::Header(HeaderEncounterMechanic {
                description: section.section_description,
            }),
            EncounterSectionType::Overview => EncounterMechanic::Overview(OverviewEncounterMechanic {
                description: section.section_description,
            }),
            EncounterSectionType::Ability => EncounterMechanic::Ability(AbilityEncounterMechanic {
                description: section.section_description,
            }),
            EncounterSectionType::Creature => EncounterMechanic::Creature(CreatureEncounterMechanic {
                description: section.section_description,
            }),
            EncounterSectionType::Unknown => EncounterMechanic::Unknown,
        };
    }
}
