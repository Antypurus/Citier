use std::collections::HashSet;
use std::collections::hash_map::*;

use duckdb::ErrorCode::Unknown;

use crate::wowdb::encounter_section::EncounterSectionType::Root;

/* Table:
 ┌───────────────────────────────────┐
│      JournalEncounterSection      │
│                                   │
│ ID                        bigint  │
│ Title_lang                varchar │
│ BodyText_lang             varchar │
│ JournalEncounterID        bigint  │
│ OrderIndex                bigint  │
│ ParentSectionID           bigint  │
│ FirstChildSectionID       bigint  │
│ NextSiblingSectionID      bigint  │
│ Type                      bigint  │
│ IconCreatureDisplayInfoID bigint  │
│ UiModelSceneID            bigint  │
│ SpellID                   bigint  │
│ IconFileDataID            bigint  │
│ Flags                     bigint  │
│ IconFlags                 bigint  │
│ DifficultyMask            bigint  │
└───────────────────────────────────┘
*/

/* basic structures for containing un-correlated encounter section data from database */

#[derive(Debug, PartialEq, Eq)]
enum EncounterSectionType {
    Root,
    Ability,
    Creature,
    Overview,
    Unknown,
}

#[derive(Debug)]
pub struct JournalEncounterSection {
    pub id: u64,
    pub section_name: String,
    pub section_description: String,
    pub order_index: i64,
    pub parent_id: u64,
    pub first_child_id: u64,
    pub next_sibling_id: u64,
    pub section_type: EncounterSectionType,
    pub spell_id: u64,
    pub flags: i64,
    pub icon_flags: i64,
    pub difficulty_mask: i64,
}

#[derive(Debug)]
pub struct JournalEncounterSectionList {
    pub section_id_map: HashMap<u64, JournalEncounterSection>,
}

impl EncounterSectionType {
    pub fn from_value(type_value: i64) -> Self {
        return match type_value {
            0 => EncounterSectionType::Root,
            1 => EncounterSectionType::Creature,
            2 => EncounterSectionType::Ability,
            3 => EncounterSectionType::Overview,
            _ => EncounterSectionType::Unknown,
        };
    }
}

impl JournalEncounterSection {
    pub fn from_row(row: &duckdb::Row) -> Result<Self, duckdb::Error> {
        return Ok(JournalEncounterSection {
            id: row.get(0)?,
            section_name: row.get(1).unwrap_or_default(),
            section_description: row.get(2).unwrap_or_default(),
            order_index: row.get(3)?,
            parent_id: row.get(4)?,
            first_child_id: row.get(5)?,
            next_sibling_id: row.get(6)?,
            section_type: EncounterSectionType::from_value(row.get(7)?),
            spell_id: row.get(8)?,
            flags: row.get(9)?,
            icon_flags: row.get(10)?,
            difficulty_mask: row.get(11)?,
        });
    }
}

impl<'a> IntoIterator for &'a JournalEncounterSectionList {
    type Item = &'a JournalEncounterSection;
    type IntoIter = std::collections::hash_map::Values<'a, u64, JournalEncounterSection>;

    fn into_iter(self) -> Self::IntoIter {
        return self.section_id_map.values();
    }
}

/* Structs that make up section tree for an encounter */
#[derive(Debug)]
enum EncounterMechanic {
    Header,
    Overview,
    Creature,
    Ability,
    Unknown,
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
pub struct EncounterMechanicsTree {
    roots: Vec<EncounterMechanicsNode>,
}

impl EncounterMechanicsNode {
    /// Number of nodes in the subtree rooted at this node, including itself.
    pub fn node_count(&self) -> usize {
        return 1 + self.children.iter().map(|child| child.node_count()).sum::<usize>();
    }
}

impl EncounterMechanicsTree {
    /// Total number of mechanics nodes across all roots.
    pub fn node_count(&self) -> usize {
        return self.roots.iter().map(|root| root.node_count()).sum();
    }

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
}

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

/* Pretty printing: `println!("{tree}")` draws the tree with box-drawing characters */

impl std::fmt::Display for EncounterMechanic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let label = match self {
            EncounterMechanic::Header => "Header",
            EncounterMechanic::Overview => "Overview",
            EncounterMechanic::Creature => "Creature",
            EncounterMechanic::Ability => "Ability",
            EncounterMechanic::Unknown => "Unknown",
        };
        // `pad` (not `write!`) so width/alignment flags like {:<8} work.
        return f.pad(label);
    }
}

impl EncounterMechanicsNode {
    /// Writes this node's own line: `Title  [Type #id, spell N]`.
    fn fmt_line(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let title = if self.title.is_empty() { "(untitled)" } else { self.title.as_str() };
        write!(f, "{title}  [{} #{}", self.node, self.section_id)?;
        if self.spell_id != 0 {
            write!(f, ", spell {}", self.spell_id)?;
        }
        return writeln!(f, "]");
    }

    /// Writes this node's children. `prefix` is the indentation (with `│` guides)
    /// that every line below this node starts with.
    fn fmt_children(&self, f: &mut std::fmt::Formatter<'_>, prefix: &str) -> std::fmt::Result {
        for (index, child) in self.children.iter().enumerate() {
            let is_last = index == self.children.len() - 1;
            let (branch, continuation) = if is_last { ("└── ", "    ") } else { ("├── ", "│   ") };

            write!(f, "{prefix}{branch}")?;
            child.fmt_line(f)?;
            child.fmt_children(f, &format!("{prefix}{continuation}"))?;
        }
        return Ok(());
    }
}

impl std::fmt::Display for EncounterMechanicsTree {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (index, root) in self.roots.iter().enumerate() {
            if index > 0 {
                writeln!(f)?; // blank line between top-level sections
            }
            root.fmt_line(f)?;
            root.fmt_children(f, "")?;
        }
        return Ok(());
    }
}
