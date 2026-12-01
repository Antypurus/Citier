.read queries/db_tables.sql

set variable raid_id = (
	select id from JournalInstance where Name_lang like 'The Venomous Abyss'
);

-- select getvariable('raid_id');

set variable boss_encounter_id = (
	select id from JournalEncounter where JournalInstanceID = getvariable('raid_id') and Name_lang like 'Ula''tek'
);

-- select * from JournalEncounterCreature where JournalEncounterID = getvariable('boss_encounter_id');

DESCRIBE JournalEncounterSection;
DESCRIBE JournalEncounterCreature;
--select Title_lang, BodyText_lang, Type, SpellID from JournalEncounterSection where JournalEncounterID = getvariable('boss_encounter_id') and SpellID <> 0;

DESCRIBE SpellName;
select 
	spell.ID as 'Spell ID',
	spell.Name_lang as 'Spell Name',
	encounter.Title_lang as 'Boss Ability Name',
	encounter.BodyText_lang as 'Boss Ability Description',
	encounter.ParentSectionID as 'Parent ID'
from 
	JournalEncounterSection encounter 
	JOIN SpellName spell on spell.ID = encounter.SpellID
where 
	encounter.JournalEncounterID = getvariable('boss_encounter_id')
	and encounter.SpellID <> 0
;

 -- .last

