//! Pretty printing: `println!("{tree}")` draws the tree with box-drawing characters.

use std::borrow::Cow;
use std::fmt;

use super::{EncounterMechanic, EncounterMechanicsNode, EncounterMechanicsTree};

// Pieces used to draw the tree. Each is 4 columns wide so the levels line up.
/// Connects a child that has more siblings after it.
const BRANCH_MIDDLE: &str = "├── ";
/// Connects the last child of a parent.
const BRANCH_LAST: &str = "└── ";
/// Indentation under a child that has more siblings after it: keeps the parent's line going.
const INDENT_CONTINUING: &str = "│   ";
/// Indentation under the last child: the parent's line has ended, so just blank space.
const INDENT_FINISHED: &str = "    ";

impl fmt::Display for EncounterMechanicsTree {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut is_first_root: bool = true;
        for root in &self.roots {
            // Blank line between top-level sections.
            if !is_first_root {
                writeln!(f)?;
            }
            is_first_root = false;

            // Roots are drawn without a branch, flush against the left edge.
            root.fmt_line(f)?;
            root.fmt_children(f, "")?;
        }
        return Ok(());
    }
}

impl EncounterMechanicsNode {
    /// Writes this node's own line: `Title  [Type #id, spell N]`.
    fn fmt_line(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let title: &str;
        if self.title.is_empty() {
            title = "(untitled)";
        } else {
            title = self.title.as_str();
        }

        write!(f, "{title}  [{} #{}", self.node, self.section_id)?;
        if self.spell_id != 0 {
            write!(f, ", spell {}", self.spell_id)?;
        }
        return writeln!(f, "]");
    }

    /// Writes this node's children, one line each, followed by their own children.
    ///
    /// `prefix` is the indentation (with `│` guides) that every line below this node starts with.
    /// Each level adds 4 columns to it before recursing.
    fn fmt_children(&self, f: &mut fmt::Formatter<'_>, prefix: &str) -> fmt::Result {
        let last_child_index: usize = self.children.len().saturating_sub(1);

        for (child_index, child) in self.children.iter().enumerate() {
            let is_last_child: bool = child_index == last_child_index;

            let branch: &str;
            let indent_for_grandchildren: &str;
            if is_last_child {
                branch = BRANCH_LAST;
                indent_for_grandchildren = INDENT_FINISHED;
            } else {
                branch = BRANCH_MIDDLE;
                indent_for_grandchildren = INDENT_CONTINUING;
            }

            // This child's line.
            write!(f, "{prefix}{branch}")?;
            child.fmt_line(f)?;

            // Everything below this child, indented one level further.
            let child_prefix: String = format!("{prefix}{indent_for_grandchildren}");
            child.fmt_children(f, &child_prefix)?;
        }
        return Ok(());
    }
}

impl fmt::Display for EncounterMechanic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Cow = "borrowed or owned": the fixed labels stay borrowed (no allocation),
        // only the header with a description allocates a String.
        let label: Cow<str> = match self {
            EncounterMechanic::Header(header_node) => {
                if !header_node.description.is_empty() {
                    Cow::Owned(format!("Header - {}", header_node.description))
                } else {
                    Cow::Borrowed("Header")
                }
            }
            EncounterMechanic::Overview(overview_node) => {
                if !overview_node.description.is_empty() {
                    Cow::Owned(format!("Overview - {}", overview_node.description))
                } else {
                    Cow::Borrowed("Overview")
                }
            }
            EncounterMechanic::Creature(creature_node) => {
                if !creature_node.description.is_empty() {
                    Cow::Owned(format!("Creature - {}", creature_node.description))
                } else {
                    Cow::Borrowed("Creature")
                }
            }
            EncounterMechanic::Ability(ability_node) => {
                if !ability_node.description.is_empty() {
                    Cow::Owned(format!("Ability - {}", ability_node.description))
                } else {
                    Cow::Borrowed("Ability")
                }
            }
            EncounterMechanic::Unknown => Cow::Borrowed("Unknown"),
        };
        // Single exit through `pad`, so width/alignment/precision flags like {:<8} or {:.40}
        // apply to every variant.
        return f.pad(&label);
    }
}
