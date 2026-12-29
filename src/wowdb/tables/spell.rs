use duckdb::{Connection, Row};

use crate::wowdb::{
    self,
    dbcon::WoWDB,
    text_parser::{GatherTooltipSpellTextPlaceholders, SpellTextPlaceholder},
};

/* Table:
┌──────────────────────────────┐
│            Spell             │
│                              │
│ ID                   bigint  │
│ Name_lang            varchar │
│ NameSubtext_lang     varchar │
│ Description_lang     varchar │
│ AuraDescription_lang varchar │
└──────────────────────────────┘
*/

#[derive(Debug)]
pub struct SpellData {
    pub id: u64,
    pub name: String,
    pub description: String,
    pub aura_description: String,
}

impl SpellData {
    pub const GET_SPELL_DATA_BY_ID_QUERY_TEXT: &str = "
        SELECT 
            id, Name_lang, Description_lang, AuraDescription_lang 
        FROM Spell WHERE ID = ? 
        LIMIT 1;
    ";

    pub fn from_row(row: &duckdb::Row) -> Result<Self, duckdb::Error> {
        return Ok(SpellData {
            id: row.get(0)?,
            name: row.get(1)?,
            description: row.get(2).unwrap_or_default(),
            aura_description: row.get(3).unwrap_or_default(),
        });
    }

    pub fn get_by_id(db: &WoWDB, spell_id: u64) -> Result<Self, duckdb::Error> {
        let mut query = db.db_connection.prepare(SpellData::GET_SPELL_DATA_BY_ID_QUERY_TEXT)?;
        return query.query_one([spell_id], |row| {
            return SpellData::from_row(row);
        });
    }

    pub fn get_referenced_spells(&self) -> Vec<SpellTextPlaceholder> {
        let referenced_spell_ids = GatherTooltipSpellTextPlaceholders(&self.description);
        return referenced_spell_ids;
    }
}
