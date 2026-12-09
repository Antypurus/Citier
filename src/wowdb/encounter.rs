use duckdb::{Connection, Row};

use crate::wowdb::{self, dbcon::WoWDB, instance::JournalInstance};

/* Table:
┌───────────────────────────────┐
│       JournalEncounter        │
│                               │
│ Name_lang             varchar │
│ Description_lang      varchar │
│ Map_0                 double  │
│ Map_1                 double  │
│ ID                    bigint  │
│ JournalInstanceID     bigint  │
│ DungeonEncounterID    bigint  │
│ OrderIndex            bigint  │
│ FirstSectionID        bigint  │
│ UiMapID               bigint  │
│ MapDisplayConditionID bigint  │
│ Flags                 bigint  │
│ DifficultyMask        bigint  │
└───────────────────────────────┘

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

#[derive(Debug)]
pub struct JournalEncounter {
    pub id: u64,
    pub name: String,
    pub description: String,
    pub dungeon_encounter_id: u64,
    pub order_index: i64,
    pub first_section_id: u64,
    pub flags: i64,
}

#[derive(Debug)]
pub struct JournalEncounterList {
    pub encounters: Vec<JournalEncounter>,
}

#[derive(Debug)]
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

impl JournalEncounter {
    pub const GET_INSTANCE_ENCOUNTERS_QUERY_TEXT: &str = "
        SELECT ID, Name_lang, Description_lang, DungeonEncounterID, OrderIndex, FirstSectionID, Flags
        FROM JournalENcounter where JournalInstanceID = ?
        ORDER BY OrderIndex;";

    pub const GET_ENCOUNTER_SECTIONS_QUERY_TEXT: &str = "
        SELECT ID, Title_lang, BodyText_lang, OrderIndex, Type, SpellID, Flags, IconFlags, DifficultyMask 
        FROM JournalEncounterSection where JournalEncounterID = ?
        ORDER BY OrderIndex;";

    pub fn get_instance_encounter_list(db: &WoWDB, instance: &JournalInstance) -> Result<JournalEncounterList, duckdb::Error> {
        let mut query = db.db_connection.prepare(JournalEncounter::GET_INSTANCE_ENCOUNTERS_QUERY_TEXT)?;
        let encounters = query
            .query_map([instance.id], |row| {
                return JournalEncounter::from_row(row);
            })?
            .collect::<Result<Vec<JournalEncounter>, duckdb::Error>>()?;

        return Ok(JournalEncounterList {
            encounters: encounters,
        });
    }

    pub fn from_row(row: &duckdb::Row) -> Result<Self, duckdb::Error> {
        return Ok(JournalEncounter {
            id: row.get(0)?,
            name: row.get(1)?,
            description: row.get(2).unwrap_or_default(),
            dungeon_encounter_id: row.get(3)?,
            order_index: row.get(4)?,
            first_section_id: row.get(5)?,
            flags: row.get(6)?,
        });
    }

    pub fn get_encounter_sections(self, db: &WoWDB) -> Result<Vec<JournalEncounterSection>, duckdb::Error> {
        let mut query = db.db_connection.prepare(JournalEncounter::GET_ENCOUNTER_SECTIONS_QUERY_TEXT)?;
        return query
            .query_map([self.id], |row| {
                return Ok(JournalEncounterSection::from_row(row)?);
            })?
            .collect::<Result<Vec<JournalEncounterSection>, duckdb::Error>>();
    }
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
