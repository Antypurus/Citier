CREATE OR REPLACE MACRO wow_plain(t) AS
  replace(
    regexp_replace(
      regexp_replace(t, '\|c(n[A-Z_]+:|[0-9A-Fa-f]{8})|\|r|\|H[^|]*\|h|\|h|\|T[^|]*\|t|\|A[^|]*\|a', '', 'g'),
    '\|n', chr(10), 'g'),
  '||', '|');

set variable boss_id = (
	select id from JournalEncounter where Name_lang like 'Ula''tek'
);

WITH RECURSIVE anc AS (
  SELECT ID AS ability_id, ParentSectionID AS ancestor_id, 1 AS dist
  FROM JournalEncounterSection
  WHERE JournalEncounterID = getvariable('boss_id') AND SpellID <> 0

  UNION ALL

  SELECT a.ability_id, p.ParentSectionID, a.dist + 1
  FROM anc a
  JOIN JournalEncounterSection p ON p.ID = a.ancestor_id
  WHERE p.ParentSectionID <> 0
),
owner AS (
  SELECT a.ability_id,
         arg_min(p.Title_lang, a.dist)                AS owner,
         arg_min(p.IconCreatureDisplayInfoID, a.dist) AS owner_display
  FROM anc a
  JOIN JournalEncounterSection p ON p.ID = a.ancestor_id
  WHERE p.IconCreatureDisplayInfoID <> 0
  GROUP BY a.ability_id
),
inherited AS (
  -- icon flags from every ancestor (e.g. a "Mythic" sub-header)
  SELECT a.ability_id, bit_or(p.IconFlags) AS anc_flags
  FROM anc a
  JOIN JournalEncounterSection p ON p.ID = a.ancestor_id
  GROUP BY a.ability_id
)
SELECT s.Title_lang        AS ability,
       s.SpellID,
       n.Name_lang         AS spell_name,
       o.owner,
       CASE
         WHEN o.owner IS NULL THEN 'boss / encounter-wide'
         WHEN c.ID IS NOT NULL THEN 'boss'
         ELSE 'add'
       END                 AS source,
       CASE
         WHEN (s.IconFlags | coalesce(i.anc_flags, 0)) & (1 << 12) <> 0 THEN 'Mythic only'
         WHEN (s.IconFlags | coalesce(i.anc_flags, 0)) & (1 << 3)  <> 0 THEN 'Heroic'
         ELSE 'All'
       END                 AS difficulty,
       s.DifficultyMask,
       wow_plain(sp.Description_lang) AS tooltip
FROM JournalEncounterSection s
LEFT JOIN owner o     ON o.ability_id = s.ID
LEFT JOIN inherited i ON i.ability_id = s.ID
LEFT JOIN JournalEncounterCreature c
       ON c.JournalEncounterID = s.JournalEncounterID
      AND c.CreatureDisplayInfoID = o.owner_display
LEFT JOIN SpellName n ON n.ID = s.SpellID
LEFT JOIN Spell sp    ON sp.ID = s.SpellID
WHERE s.JournalEncounterID = getvariable('boss_id')
  AND s.SpellID <> 0
ORDER BY difficulty, source, o.owner, s.Title_lang;

.last
