use anyhow::bail;
use duckdb::*;

fn list_db_tables(connection: &duckdb::Connection) {
    let query_result = connection.prepare("SELECT table_name FROM information_schema.tables;");

    let Ok(mut query_result_values) = query_result else {
        return;
    };

    let Ok(rows) = query_result_values.query_map([], |row| Ok(row.get::<_, String>(0).unwrap_or_default())) else {
        return;
    };

    println!("DB Table list:");
    for row in rows {
        let Ok(value) = row else {
            return;
        };

        println!("{value}");
    }
}

pub fn list_boss_data(connection: &duckdb::Connection, boss_name: &str) {
    let Some(boss_id) = get_boss_encounter_id(connection, boss_name) else {
        return;
    };

    let Ok(mut dbquery) = connection.prepare(
        "
    SELECT
	    encounter.SpellID AS 'spell id',
	    spell.Name_lang AS 'spell name',
	    encounter.Title_lang AS 'boss ability name',
	    encounter.BodyText_lang AS 'boss ability description'
    FROM
	    JournalEncounterSection encounter 
	    LEFT JOIN SpellName spell on spell.ID = encounter.SpellID
    WHERE
	    encounter.JournalEncounterID = ?
	    and encounter.SpellID <> 0
    ORDER BY encounter.SpellID
    ;",
    ) else {
        return;
    };

    let Ok(rows) = dbquery.query_map([boss_id], |row| {
        return Ok((row.get::<_, u64>(0).unwrap_or_default(), row.get::<_, String>(1).unwrap_or_default(), row.get::<_, String>(2).unwrap_or_default(), row.get::<_, String>(3).unwrap_or_default()));
    }) else {
        return;
    };

    println!("{boss_name} sections:");
    for row in rows {
        let Ok(values) = row else {
            return;
        };

        let (spell_id, spell_name, section_name, section_description) = values;
        println!("{section_name} ({section_description}) -> {spell_id}:{spell_name}");
    }
}

pub fn get_boss_encounter_id(connection: &duckdb::Connection, boss_name: &str) -> Option<u64> {
    let mut dbquery = match connection.prepare("select id from JournalEncounter where Name_lang like ?;") {
        Err(error) => {
            eprint!("Failed to create prepared statement to fetch boss id: {error}");
            return None;
        }
        Ok(value) => value,
    };

    let boss_id = match dbquery.query_row([boss_name], |row| {
        return Ok(row.get::<_, u64>(0).unwrap_or_default());
    }) {
        Err(error) => {
            eprint!("Failed to map boss id: {error}");
            return None;
        }
        Ok(value) => value,
    };

    return Some(boss_id);
}

pub struct WoWDB {
    pub db_connection: duckdb::Connection,
}

impl WoWDB {
    pub fn default() -> Result<WoWDB> {
        const DEFAULT_WOWDB_PATH: &str = "data/wowdb/wow.db";
        return WoWDB::connect(DEFAULT_WOWDB_PATH);
    }

    pub fn connect(db_path: &str) -> Result<WoWDB> {
        let db_con_config = duckdb::Config::default().access_mode(duckdb::AccessMode::ReadOnly)?;
        let db_connection = Connection::open_with_flags(db_path, db_con_config)?;
        return Ok(WoWDB { db_connection: db_connection });
    }

    pub fn get_table_list(self) -> Result<Vec<String>> {
        const TABLE_LIST_QUERY_TEXT: &str = "
        SELECT table_name
        FROM information_schema.tables;
        ";

        let mut query = self.db_connection.prepare(TABLE_LIST_QUERY_TEXT)?;
        return query
            .query_map([], |row| {
                return Ok(row.get(0)?);
            })?
            .collect();
    }
}
