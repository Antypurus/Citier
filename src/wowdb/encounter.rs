use duckdb::{Connection, Row};

use crate::wowdb::{dbcon::WoWDB, instance::JournalInstance};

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
}
