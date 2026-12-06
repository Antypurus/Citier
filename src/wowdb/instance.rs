use duckdb::{Connection, Row};

use crate::wowdb::dbcon::WoWDB;

/* Table:
┌───────────────────────────────┐
│        JournalInstance        │
│                               │
│ ID                    bigint  │
│ Name_lang             varchar │
│ Description_lang      varchar │
│ MapID                 bigint  │
│ BackgroundFileDataID  bigint  │
│ ButtonFileDataID      bigint  │
│ ButtonSmallFileDataID bigint  │
│ LoreFileDataID        bigint  │
│ Flags                 bigint  │
│ AreaID                bigint  │
│ CovenantID            bigint  │
└───────────────────────────────┘
 */

#[derive(Debug)]
pub struct JournalInstance {
    pub id: u64,
    pub name: String,
    pub description: String,
    pub flags: u64,
}

#[derive(Debug)]
pub struct JournalInstanceList {
    pub instances: Vec<JournalInstance>,
}

impl JournalInstance {
    pub const RAID_LIST_QUERY_TEXT: &str = "SELECT ID, Name_lang, Description_lang, Flags FROM JournalInstance order by ID;";

    pub fn from_row(row: &duckdb::Row) -> Result<Self, duckdb::Error> {
        return Ok(JournalInstance {
            id: row.get(0)?,
            name: row.get(1)?,
            description: row.get(2).unwrap_or_default(),
            flags: row.get(3)?,
        });
    }

    pub fn get_instance_list(db: &WoWDB) -> Result<JournalInstanceList, duckdb::Error> {
        let mut query = db.db_connection.prepare(JournalInstance::RAID_LIST_QUERY_TEXT)?;
        let instances = query
            .query_map([], |row| {
                return JournalInstance::from_row(row);
            })?
            .collect::<Result<Vec<JournalInstance>, duckdb::Error>>()?;

        return Ok(JournalInstanceList {
            instances: instances,
        });
    }
}
