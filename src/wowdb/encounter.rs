use duckdb::{Connection, Row};

use crate::wowdb::{dbcon::WoWDB, instance::JournalInstance};

/* Table:
 */

pub struct JournalEncounter {
    pub id: u64,
    pub name: String,
    pub description: String,
}

pub struct JournalEncounterList {
    pub encounters: Vec<JournalEncounter>,
}

impl JournalEncounter {
    pub fn get_instance_encounter_list(db: &WoWDB, instance: &JournalInstance) -> Result<JournalEncounterList, duckdb::Error> {
        return Err(duckdb::Error::MultipleStatement);
    }
}
