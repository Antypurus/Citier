-- .read queries/db_tables.sql

set variable raid_id = (
	select id from JournalInstance where Name_lang like 'The Venomous Abyss'
);

-- select getvariable('raid_id');

set variable boss_encounter_id = (
	select id from JournalEncounter where JournalInstanceID = getvariable('raid_id') and Name_lang like 'Ula''tek'
);

select dungeon_enc.* from 
	JournalEncounter encounter
	join DungeonEncounter dungeon_enc on dungeon_enc.id = encounter.DungeonEncounterID
where encounter.JournalInstanceID = getvariable('raid_id');

-- select * from JournalEncounterCreature where JournalEncounterID = getvariable('boss_encounter_id');

DESCRIBE DungeonEncounter;
DESCRIBE JournalEncounterSection;
DESCRIBE JournalEncounterCreature;
--select Title_lang, BodyText_lang, Type, SpellID from JournalEncounterSection where JournalEncounterID = getvariable('boss_encounter_id') and SpellID <> 0;

DESCRIBE SpellName;
select 
	spell.id as 'spell id',
	spell.name_lang as 'spell name',
	encounter.title_lang as 'boss ability name',
	encounter.bodytext_lang as 'boss ability description',
	encounter.parentsectionid as 'parent id'
from 
	journalencountersection encounter 
	join spellname spell on spell.id = encounter.spellid
where 
	encounter.journalencounterid = getvariable('boss_encounter_id')
	and encounter.spellid <> 0
order by encounter.spellid
;

 -- .last

