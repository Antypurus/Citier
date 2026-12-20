//! Pretty printing: `println!("{tree}")` draws the tree with box-drawing characters.
//!
//! Spell references in journal text are coloured in the terminal with the colour from the
//! WoW markup. Use the alternate flag, `format!("{tree:#}")`, for plain text without colour
//! codes (e.g. when writing to a file).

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

/// Maximum width of description text before it wraps, not counting the tree indentation.
const TEXT_WIDTH: usize = 80;
/// Extra indentation for text under a detail heading (`Description:`, `Spell:`, `Aura:`).
const DETAIL_TEXT_INDENT: &str = "    ";
/// Indentation for the continuation lines of a wrapped `• bullet` line, so they line up
/// with the text after the bullet.
const BULLET_HANGING_INDENT: &str = "  ";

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
            root.fmt_entry(f, "")?;
            root.fmt_children(f, "")?;
        }
        return Ok(());
    }
}

impl EncounterMechanicsNode {
    /// Writes this node's entry: its title line, then its details (description, spell)
    /// indented underneath.
    ///
    /// The caller has already written the indentation and branch (`├── `) in front of the
    /// title. `child_prefix` is the indentation every line below this node starts with,
    /// the same one this node's children get.
    fn fmt_entry(&self, f: &mut fmt::Formatter<'_>, child_prefix: &str) -> fmt::Result {
        self.fmt_title_line(f)?;

        // The details sit between this node and its children. If there are children, draw a `│`
        // so the line from this node down to its first child isn't interrupted by the details.
        let guide: &str = if self.children.is_empty() { INDENT_FINISHED } else { INDENT_CONTINUING };
        let details_prefix: String = format!("{child_prefix}{guide}");

        let wrote_details: bool = self.fmt_details(f, &details_prefix)?;
        if wrote_details {
            // Blank line (keeping the guides) to separate these details from the next entry.
            writeln!(f, "{}", details_prefix.trim_end())?;
        }
        return Ok(());
    }

    /// Writes the short first line of an entry: `Title  (Type #id)`.
    fn fmt_title_line(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let title: &str = if self.title.is_empty() { "(untitled)" } else { self.title.as_str() };
        return writeln!(f, "{title}  ({} #{})", self.node, self.section_id);
    }

    /// Writes the section description and spell information, each line starting with
    /// `details_prefix`. Returns whether anything was written.
    fn fmt_details(&self, f: &mut fmt::Formatter<'_>, details_prefix: &str) -> Result<bool, fmt::Error> {
        let mut wrote_anything: bool = false;

        // Every block is a heading line followed by its text, indented one step further.
        let detail_text_prefix: String = format!("{details_prefix}{DETAIL_TEXT_INDENT}");

        let description: &str = self.node.description();
        if !description.is_empty() {
            writeln!(f, "{details_prefix}Description:")?;
            write_wrapped_text(f, &detail_text_prefix, description)?;
            wrote_anything = true;
        }

        if let Some(spell) = &self.spell {
            writeln!(f, "{details_prefix}Spell: {} ({})", spell.name, spell.id)?;
            if !spell.description.is_empty() {
                write_wrapped_text(f, &detail_text_prefix, &spell.description)?;
            }
            if !spell.aura_description.is_empty() {
                writeln!(f, "{details_prefix}Aura:")?;
                write_wrapped_text(f, &detail_text_prefix, &spell.aura_description)?;
            }
            {
                writeln!(f, "{details_prefix}References:")?;

                let references = spell.get_referenced_spells();
                for reference in references {
                    write_wrapped_text(f, &detail_text_prefix, &reference)?;
                }
            }
            wrote_anything = true;
        }

        return Ok(wrote_anything);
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

            // Everything below this child's title line is indented one level further.
            let child_prefix: String = format!("{prefix}{indent_for_grandchildren}");

            // This child's entry (title line + details), then its own children.
            write!(f, "{prefix}{branch}")?;
            child.fmt_entry(f, &child_prefix)?;
            child.fmt_children(f, &child_prefix)?;
        }
        return Ok(());
    }
}

impl fmt::Display for EncounterMechanic {
    /// Just the short type label. The description is printed on its own lines under the
    /// title (see `fmt_details`), so it doesn't crowd the title line.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label: &str = match self {
            EncounterMechanic::Header(_) => "Header",
            EncounterMechanic::Overview(_) => "Overview",
            EncounterMechanic::Creature(_) => "Creature",
            EncounterMechanic::Ability(_) => "Ability",
            EncounterMechanic::Unknown => "Unknown",
        };
        // `pad` (not `write!`) so width/alignment flags like {:<8} work.
        return f.pad(label);
    }
}

impl EncounterMechanic {
    /// The journal text of this section, or "" if the variant has none.
    fn description(&self) -> &str {
        return match self {
            EncounterMechanic::Header(header) => header.description.as_str(),
            EncounterMechanic::Overview(overview) => overview.description.as_str(),
            EncounterMechanic::Creature(creature) => creature.description.as_str(),
            EncounterMechanic::Ability(ability) => ability.description.as_str(),
            EncounterMechanic::Unknown => "",
        };
    }
}

/* Text helpers */

/// ANSI escape code that switches the text colour back to the terminal's default.
const ANSI_DEFAULT_COLOR: &str = "\x1b[39m";

/// Writes journal text with its markup converted and wrapped to `TEXT_WIDTH`, every line
/// starting with `prefix`. Line breaks in the source text are kept; blank lines keep the
/// tree guides but no trailing spaces.
///
/// Colours from the markup become terminal colours, unless the formatter's alternate flag
/// (`{:#}`) is set. A coloured span that wraps onto the next line is closed at the end of each
/// line and reopened after the prefix, so the tree guides themselves never get coloured.
fn write_wrapped_text(f: &mut fmt::Formatter<'_>, prefix: &str, raw_text: &str) -> fmt::Result {
    let use_color: bool = !f.alternate();
    let text: String = convert_journal_markup(raw_text, use_color);

    // The colour that is still switched on from the previous line, if a coloured span
    // was wrapped. Holds the ANSI code to switch it back on.
    let mut active_color: Option<String> = None;

    // `lines()` splits on "\n" and also drops the "\r" of "\r\n" line endings.
    for source_line in text.lines() {
        let wrapped_lines: Vec<String> = wrap_words(source_line, TEXT_WIDTH);

        if wrapped_lines.is_empty() {
            // An empty source line: a paragraph break.
            writeln!(f, "{}", prefix.trim_end())?;
            continue;
        }

        let is_bullet_line: bool = source_line.trim_start().starts_with('•');
        for (wrapped_index, wrapped_line) in wrapped_lines.iter().enumerate() {
            let is_continuation: bool = wrapped_index > 0;
            let hanging_indent: &str = if is_bullet_line && is_continuation { BULLET_HANGING_INDENT } else { "" };

            // Prefix first, uncoloured.
            write!(f, "{prefix}{hanging_indent}")?;

            // Reopen a colour carried over from the previous line.
            if let Some(color_code) = &active_color {
                write!(f, "{color_code}")?;
            }

            write!(f, "{wrapped_line}")?;

            // If a colour is still on at the end of this line, close it so it doesn't leak into
            // the next line's prefix. It is reopened at the start of the next line.
            active_color = color_active_after(wrapped_line, active_color);
            if active_color.is_some() {
                write!(f, "{ANSI_DEFAULT_COLOR}")?;
            }
            writeln!(f)?;
        }
    }
    return Ok(());
}

/// Splits one line of text into lines of at most `width` visible characters, breaking between
/// words. A single word longer than `width` gets a line of its own rather than being cut.
/// Returns an empty Vec for a line with no words.
fn wrap_words(line: &str, width: usize) -> Vec<String> {
    let mut wrapped_lines: Vec<String> = Vec::new();
    let mut current_line: String = String::new();
    let mut current_width: usize = 0; // visible characters, not bytes

    for word in line.split_whitespace() {
        let word_width: usize = visible_width(word);

        let line_has_words: bool = current_width > 0;
        let word_fits: bool = current_width + 1 + word_width <= width; // +1 for the space
        if line_has_words && !word_fits {
            // `mem::take` hands over the finished line and leaves an empty String to continue with.
            wrapped_lines.push(std::mem::take(&mut current_line));
            current_width = 0;
        }

        if current_width > 0 {
            current_line.push(' ');
            current_width += 1;
        }
        current_line.push_str(word);
        current_width += word_width;
    }

    if current_width > 0 {
        wrapped_lines.push(current_line);
    }
    return wrapped_lines;
}

/// Number of characters that actually show up in the terminal: ANSI escape codes
/// (`ESC [ ... m`) take no space, and characters are counted rather than bytes
/// (`•` is 3 bytes but 1 column).
fn visible_width(text: &str) -> usize {
    let mut width: usize = 0;
    let mut inside_escape_code: bool = false;

    for character in text.chars() {
        if inside_escape_code {
            // Escape codes we produce always end with `m`.
            if character == 'm' {
                inside_escape_code = false;
            }
            continue;
        }

        if character == '\x1b' {
            inside_escape_code = true;
            continue;
        }

        width += 1;
    }
    return width;
}

/// Works out which colour is switched on after `line` has been written, starting from
/// `color_at_start`. Returns the ANSI code to reopen it, or `None` if no colour is on.
fn color_active_after(line: &str, color_at_start: Option<String>) -> Option<String> {
    let mut active_color: Option<String> = color_at_start;
    let mut remaining: &str = line;

    // Walk through every escape code in the line; the last one wins.
    while let Some(escape_start) = remaining.find('\x1b') {
        let from_escape: &str = &remaining[escape_start..];
        let escape_end: usize = match from_escape.find('m') {
            Some(position) => position,
            None => break, // incomplete code; can't happen with codes we produce
        };

        let escape_code: &str = &from_escape[..=escape_end];
        if escape_code == ANSI_DEFAULT_COLOR {
            active_color = None;
        } else {
            active_color = Some(escape_code.to_string());
        }

        remaining = &from_escape[escape_end + 1..];
    }

    return active_color;
}

/// Turns the 8 hex digits of a WoW colour code (`AARRGGBB`) into an ANSI 24-bit colour code.
/// The alpha part is ignored. Returns `None` if the digits aren't valid hex.
fn ansi_color_from_wow_color(hex_digits: &str) -> Option<String> {
    // Checking for ASCII hex digits first also makes the byte slicing below safe.
    let is_valid: bool = hex_digits.len() == 8 && hex_digits.chars().all(|digit| digit.is_ascii_hexdigit());
    if !is_valid {
        return None;
    }

    // `.ok()?` turns a parse error into an early `return None`.
    let red: u8 = u8::from_str_radix(&hex_digits[2..4], 16).ok()?;
    let green: u8 = u8::from_str_radix(&hex_digits[4..6], 16).ok()?;
    let blue: u8 = u8::from_str_radix(&hex_digits[6..8], 16).ok()?;

    return Some(format!("\x1b[38;2;{red};{green};{blue}m"));
}

/// Converts the WoW UI markup in journal text into something readable in a terminal:
///
/// - `$bullet;`            becomes `• `
/// - `|cAARRGGBB` ... `|r` colour codes become terminal colours if `use_color` is set,
///                         and are removed otherwise (the text itself is always kept)
/// - `|Hspell:123|h[Name]|h` hyperlinks become `[Name]`
/// - `$[15,16` ... `$]`    difficulty-specific text: the opening marker becomes a label like
///                         `(Heroic, Mythic) ` in front of the text, the closing marker is removed
///
/// Spell variables such as `$s1` or `$@spellname123` are left as they are; resolving them
/// needs data from other tables.
fn convert_journal_markup(text: &str, use_color: bool) -> String {
    let text: String = text.replace("$bullet;", "• ");
    let mut converted: String = String::with_capacity(text.len());

    // `peekable` lets us look at the next character without consuming it.
    let mut characters = text.chars().peekable();
    while let Some(character) = characters.next() {
        // `$[<difficulty ids>`: start of difficulty-specific text.
        if character == '$' && characters.peek() == Some(&'[') {
            characters.next(); // the `[`

            // The id list is made of `!`, digits and commas, e.g. `!15` or `15,16`.
            let mut difficulty_id_list: String = String::new();
            while let Some(&next_character) = characters.peek() {
                let is_part_of_list: bool = next_character == '!' || next_character == ',' || next_character.is_ascii_digit();
                if !is_part_of_list {
                    break;
                }
                difficulty_id_list.push(next_character);
                characters.next();
            }

            // The text usually starts on the next line (or after a blank line). Skip that
            // whitespace so the label sits directly in front of the text it belongs to.
            while let Some(&next_character) = characters.peek() {
                if !next_character.is_whitespace() {
                    break;
                }
                characters.next();
            }

            if let Some(label) = difficulty_label(&difficulty_id_list) {
                converted.push_str(&label);
            }
            continue;
        }

        // `$]`: end of difficulty-specific text.
        if character == '$' && characters.peek() == Some(&']') {
            characters.next(); // the `]`
            continue;
        }

        if character != '|' {
            converted.push(character);
            continue;
        }

        // A `|` starts an escape code; the character after it says which one.
        match characters.next() {
            // `|cAARRGGBB`: start of colour.
            Some('c') => {
                let mut hex_digits: String = String::with_capacity(8);
                for _ in 0..8 {
                    if let Some(digit) = characters.next() {
                        hex_digits.push(digit);
                    }
                }

                if use_color {
                    if let Some(color_code) = ansi_color_from_wow_color(&hex_digits) {
                        converted.push_str(&color_code);
                    }
                }
            }
            // `|r`: end of colour.
            Some('r') => {
                if use_color {
                    converted.push_str(ANSI_DEFAULT_COLOR);
                }
            }
            // `|H<link target>|h`: start of a hyperlink. Skip everything up to and including `|h`.
            Some('H') => {
                while let Some(link_character) = characters.next() {
                    if link_character == '|' && characters.peek() == Some(&'h') {
                        characters.next(); // the `h`
                        break;
                    }
                }
            }
            // `|h`: end of the hyperlink's visible text.
            Some('h') => {}
            // Not a code we know: keep it as it was.
            Some(other_character) => {
                converted.push('|');
                converted.push(other_character);
            }
            None => converted.push('|'),
        }
    }

    return converted;
}

/// Builds the label shown in front of difficulty-specific text, e.g. `(Heroic, Mythic) ` for
/// the id list `15,16`. Returns `None` if the list has no ids (some entries are just `$[!`).
///
/// A leading `!` is ignored: in the data both `$[!16` and `$[15,16` are followed by text that
/// applies to the listed difficulties ("In Mythic difficulty, ...").
fn difficulty_label(difficulty_id_list: &str) -> Option<String> {
    let mut difficulty_names: Vec<String> = Vec::new();

    for id_text in difficulty_id_list.trim_start_matches('!').split(',') {
        let id_text: &str = id_text.trim();
        if id_text.is_empty() {
            continue; // e.g. the trailing comma in `!8,23,`
        }

        let difficulty_name: String = match id_text.parse::<u32>() {
            Ok(difficulty_id) => match difficulty_name(difficulty_id) {
                Some(known_name) => known_name.to_string(),
                None => format!("Difficulty {difficulty_id}"),
            },
            Err(_) => format!("Difficulty {id_text}"),
        };

        // Dungeon and raid ids can share a name ("Heroic" is 2 and 15); show each name once.
        if !difficulty_names.contains(&difficulty_name) {
            difficulty_names.push(difficulty_name);
        }
    }

    if difficulty_names.is_empty() {
        return None;
    }
    return Some(format!("({}) ", difficulty_names.join(", ")));
}

/// Display name for a WoW difficulty id. The database has no `Difficulty` table, so the
/// ids used by journal text are listed here. Unknown ids return `None`.
fn difficulty_name(difficulty_id: u32) -> Option<&'static str> {
    return match difficulty_id {
        1 => Some("Normal"),            // dungeon
        2 => Some("Heroic"),            // dungeon
        3 => Some("10 Player"),         // legacy raid
        4 => Some("25 Player"),         // legacy raid
        5 => Some("10 Player Heroic"),  // legacy raid
        6 => Some("25 Player Heroic"),  // legacy raid
        7 => Some("Looking For Raid"),  // legacy raid
        8 => Some("Mythic+"),           // dungeon (keystone)
        9 => Some("40 Player"),         // legacy raid
        14 => Some("Normal"),           // raid
        15 => Some("Heroic"),           // raid
        16 => Some("Mythic"),           // raid
        17 => Some("Looking For Raid"), // raid
        23 => Some("Mythic"),           // dungeon
        24 => Some("Timewalking"),      // dungeon
        33 => Some("Timewalking"),      // raid
        _ => None,
    };
}
