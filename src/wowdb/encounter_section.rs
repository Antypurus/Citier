use std::collections::hash_map::*;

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
            section_type: EncounterSectionType::from_value(row.get(4)?),
            spell_id: row.get(5)?,
            flags: row.get(6)?,
            icon_flags: row.get(7)?,
            difficulty_mask: row.get(8)?,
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
enum EncounterMechanic {
    Header,
    Overview,
    Creature,
    Ability,
    Unknown,
}

pub struct EncounterMechanicsNode {
    node: EncounterMechanic,
    children: Vec<EncounterMechanicsNode>,
}

pub struct EncounterMechanicsTree {
    roots: Vec<EncounterMechanicsNode>,
}

impl EncounterMechanicsTree {
    pub fn from_section_list(sections: JournalEncounterSectionList) -> Self {
        let mut roots: Vec<EncounterMechanicsNode> = Vec::new();
        for section in sections.section_id_map {
            if section.1.section_type != EncounterSectionType::Root {
                continue;
            };

            roots.push(EncounterMechanicsNode {
                node: EncounterMechanic::Header,
                children: Vec::new(),
            });
        }

        return EncounterMechanicsTree {
            roots: Vec::new(),
        };
    }
}
