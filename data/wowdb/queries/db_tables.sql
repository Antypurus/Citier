-- encounter data
create or replace table JournalEncounter as select * from '12.2.0_ptr/JournalEncounter.csv';
create or replace table JournalEncounterCreature as select * from '12.2.0_ptr/JournalEncounterCreature.csv';
create or replace table JournalEncounterSection as select * from '12.2.0_ptr/JournalEncounterSection.csv';
create or replace table JournalInstance as select * from '12.2.0_ptr/JournalInstance.csv';
create or replace table DungeonEncounter as select * from '12.2.0_ptr/DungeonEncounter.csv';

-- spell data
create or replace table Spell as select * from '12.2.0_ptr/Spell.csv';
create or replace table SpellCastTimes as select * from '12.2.0_ptr/SpellCastTimes.csv';
create or replace table SpellDuration as select * from '12.2.0_ptr/SpellDuration.csv';
create or replace table SpellEffect as select * from '12.2.0_ptr/SpellEffect.csv';
create or replace table SpellMisc as select * from '12.2.0_ptr/SpellMisc.csv';
-- create or replace table SpellName as select * from '12.2.0_ptr/SpellName.csv';
create or replace table SpellRadius as select * from '12.2.0_ptr/SpellRadius.csv';
create or replace table SpellRange as select * from '12.2.0_ptr/SpellRange.csv';

