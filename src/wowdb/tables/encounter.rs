use duckdb::{Connection, Row};
use std::collections::HashMap;

use crate::wowdb::{self, dbcon::WoWDB, tables::encounter_section::*, tables::instance::JournalInstance};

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

impl JournalEncounter {
    pub const GET_INSTANCE_ENCOUNTERS_QUERY_TEXT: &str = "
        SELECT ID, Name_lang, Description_lang, DungeonEncounterID, OrderIndex, FirstSectionID, Flags
        FROM JournalENcounter where JournalInstanceID = ?
        ORDER BY OrderIndex;";

    pub const GET_ENCOUNTER_SECTIONS_QUERY_TEXT: &str = "
        SELECT 
            ID, Title_lang, BodyText_lang, OrderIndex, ParentSectionID, FirstChildSectionID, NextSiblingSectionID, Type, SpellID, Flags, IconFlags, DifficultyMask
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

    pub fn get_encounter_sections(&self, db: &WoWDB) -> Result<JournalEncounterSectionList, duckdb::Error> {
        let mut query = db.db_connection.prepare(JournalEncounter::GET_ENCOUNTER_SECTIONS_QUERY_TEXT)?;
        let mut sections = query
            .query_map([self.id], |row| {
                return Ok(JournalEncounterSection::from_row(row)?);
            })?
            .collect::<Result<Vec<JournalEncounterSection>, duckdb::Error>>()?;

        let mut result_sections = JournalEncounterSectionList {
            section_id_map: HashMap::new(),
        };
        for section in sections {
            result_sections.section_id_map.insert(section.id, section);
        }

        return Ok(result_sections);
    }
}
