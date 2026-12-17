//! Pretty printing: `println!("{tree}")` draws the tree with box-drawing characters.

use std::fmt;

use super::{EncounterMechanic, EncounterMechanicsNode, EncounterMechanicsTree};

impl fmt::Display for EncounterMechanicsTree {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (index, root) in self.roots.iter().enumerate() {
            if index > 0 {
                writeln!(f)?; // blank line between top-level sections
            }
            root.fmt_line(f)?;
            root.fmt_children(f, "")?;
        }
        return Ok(());
    }
}

impl EncounterMechanicsNode {
    /// Writes this node's own line: `Title  [Type #id, spell N]`.
    fn fmt_line(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let title = if self.title.is_empty() { "(untitled)" } else { self.title.as_str() };
        write!(f, "{title}  [{} #{}", self.node, self.section_id)?;
        if self.spell_id != 0 {
            write!(f, ", spell {}", self.spell_id)?;
        }
        return writeln!(f, "]");
    }

    /// Writes this node's children. `prefix` is the indentation (with `│` guides)
    /// that every line below this node starts with.
    fn fmt_children(&self, f: &mut fmt::Formatter<'_>, prefix: &str) -> fmt::Result {
        for (index, child) in self.children.iter().enumerate() {
            let is_last = index == self.children.len() - 1;
            let (branch, continuation) = if is_last { ("└── ", "    ") } else { ("├── ", "│   ") };

            write!(f, "{prefix}{branch}")?;
            child.fmt_line(f)?;
            child.fmt_children(f, &format!("{prefix}{continuation}"))?;
        }
        return Ok(());
    }
}

impl fmt::Display for EncounterMechanic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            EncounterMechanic::Header { .. } => "Header",
            EncounterMechanic::Overview => "Overview",
            EncounterMechanic::Creature => "Creature",
            EncounterMechanic::Ability => "Ability",
            EncounterMechanic::Unknown => "Unknown",
        };
        // `pad` (not `write!`) so width/alignment flags like {:<8} work.
        return f.pad(label);
    }
}
