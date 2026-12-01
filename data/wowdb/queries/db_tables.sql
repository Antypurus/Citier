-- encounter data
create view JournalEncounter as select * from '12.1.7/JournalEncounter.csv';
create view JournalEncounterCreature as select * from '12.1.7/JournalEncounterCreature.csv';
create view JournalEncounterSection as select * from '12.1.7/JournalEncounterSection.csv';
create view JournalInstance as select * from '12.1.7/JournalInstance.csv';
create view DungeonEncounter as select * from '12.1.7/DungeonEncounter.csv';

-- spell data
create view SpellCastTimes as select * from '12.1.7/SpellCastTimes.csv';
create view SpellDuration as select * from '12.1.7/SpellDuration.csv';
create view SpellEffect as select * from '12.1.7/SpellEffect.csv';
create view SpellMisc as select * from '12.1.7/SpellMisc.csv';
create view SpellName as select * from '12.1.7/SpellName.csv';
create view SpellRadius as select * from '12.1.7/SpellRadius.csv';
create view SpellRange as select * from '12.1.7/SpellRange.csv';

