-- encounter data
create or replace table JournalEncounter as select * from '12.1.7/JournalEncounter.csv';
create or replace table JournalEncounterCreature as select * from '12.1.7/JournalEncounterCreature.csv';
create or replace table JournalEncounterSection as select * from '12.1.7/JournalEncounterSection.csv';
create or replace table JournalInstance as select * from '12.1.7/JournalInstance.csv';
create or replace table DungeonEncounter as select * from '12.1.7/DungeonEncounter.csv';

-- spell data
create or replace table Spell as select * from '12.1.7/Spell.csv';
create or replace table SpellCastTimes as select * from '12.1.7/SpellCastTimes.csv';
create or replace table SpellDuration as select * from '12.1.7/SpellDuration.csv';
create or replace table SpellEffect as select * from '12.1.7/SpellEffect.csv';
create or replace table SpellMisc as select * from '12.1.7/SpellMisc.csv';
create or replace table SpellName as select * from '12.1.7/SpellName.csv';
create or replace table SpellRadius as select * from '12.1.7/SpellRadius.csv';
create or replace table SpellRange as select * from '12.1.7/SpellRange.csv';

