#![allow(warnings)]

mod log_parser;
mod wowdb;

use duckdb::arrow::compute::kernels::window;
use log_parser::event_type::EventType;
use log_parser::events::event::Event;
use log_parser::tokenizer::event_tokenizer;

use gpui::*;
use std::collections::HashSet;
use std::io::{BufRead, BufReader};
use std::process::ExitCode;
use std::process::exit;
use std::str::FromStr;
use std::{eprint, fs, println};

use crate::wowdb::dbcon::WoWDB;
use crate::wowdb::mechanics::EncounterMechanicsTree;
use crate::wowdb::tables::encounter::JournalEncounter;
use crate::wowdb::tables::instance::JournalInstance;
use crate::wowdb::tables::spell::SpellData;

// Makeup of a WoW Combat Event:
// 10 Base Parameters:
//  0 - Timestamp
//  1 - Event Type String ("SPELL_DAMAGE")
//  2 - GUID String for Source Unit
//  3 - Source Unit Name
//  4 - Flags for the source Unit
//  5 - Source Unit Raid Flags
//  6 - GUID String for destination unit
//  7 - Destination Unit Name
//  8 - Destination Unit Flags
//  9 - Destination Unit Raid Flags
// 0 - 3 Prefix Related Params
// 17 Advanced Parameters
// 0 - 10 Suffix Parameters

const COMTBAT_LOG_PATH: &str = "Archive-WoWCombatLog-083126_184807.txt";

const COMBAT_LOG_TIMESTAMP_DELIMITER: &str = "  ";

fn datamine() -> std::process::ExitCode {
    let wowdb = match WoWDB::default() {
        Ok(wowdb) => wowdb,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };

    let wordcore_raid = match JournalInstance::get_instance_by_name(&wowdb, "The Worldcore") {
        Ok(raid) => raid,
        Err(error) => {
            eprintln!("{}:{}\t{error}", file!(), line!());
            return ExitCode::FAILURE;
        }
    };
    let worldcore_encounters = match JournalEncounter::get_instance_encounter_list(&wowdb, &wordcore_raid) {
        Ok(encounters) => encounters,
        Err(error) => {
            eprintln!("{}:{}\t{error}", file!(), line!());
            return ExitCode::FAILURE;
        }
    };

    let encounter = worldcore_encounters.encounters.last().expect("failed to get first element");
    {
        println!("\n\n{}({}):{} - {}", encounter.id, encounter.order_index, encounter.name, encounter.description);
        let sections = encounter.get_encounter_sections(&wowdb).expect("failed to get encounter sections");
        let section_count = sections.section_id_map.len(); // read before the tree takes ownership
        let section_tree = EncounterMechanicsTree::from_section_list(sections, &wowdb);
        println!("{} sections, {} tree nodes\n\n{section_tree}", section_count, section_tree.node_count());
    }

    return ExitCode::SUCCESS;
}

fn logminie() -> std::process::ExitCode {
    // log parsing
    let log_file = match fs::File::open(COMTBAT_LOG_PATH) {
        Ok(file) => file,
        Err(error) => {
            eprintln!("{error}");
            exit(-1);
        }
    };
    let mut file_reader = BufReader::new(log_file);

    let mut events: Vec<Event> = Vec::new();

    let mut unhandled_event_types: HashSet<String> = HashSet::new();
    let mut event = String::new();
    loop {
        event.clear();
        match file_reader.read_line(&mut event) {
            Ok(0) => {
                //nothing left to read we can break
                break;
            }
            Ok(_) => {
                match event.split_once(COMBAT_LOG_TIMESTAMP_DELIMITER) {
                    Some((timestamp, fields)) => {
                        let split_fields: Vec<&str> = event_tokenizer(&fields);
                        match EventType::from_str(split_fields[0]) {
                            Ok(event) => event,
                            Err(_error) => {
                                unhandled_event_types.insert(String::from_str(&split_fields[0]).unwrap());
                                //eprintln!("{error}");
                                continue;
                            }
                        };

                        events.push(Event::from_fields(&timestamp, &split_fields));
                    }
                    None => {
                        eprintln!("Failed to split log line");
                    }
                };
            }
            Err(error) => {
                eprintln!("{error}");
                return ExitCode::FAILURE;
            }
        }
    }

    let mut unparsed_events: HashSet<EventType> = HashSet::new();
    for _event in &events {
        if let Event::Unhandled(info_event) = _event {
            unparsed_events.insert(info_event.event_type);
        } else {
            println!("{}", _event.to_string());
        }
    }
    println!("");
    println!("Unparsed Event Count: {}", unparsed_events.len());
    for event in unparsed_events {
        println!("\t -> {event:?}");
    }

    println!("");
    println!("Unhandled Event Count: {}", unhandled_event_types.len());
    for event in unhandled_event_types {
        println!("\t -> {event}");
    }

    return ExitCode::SUCCESS;
}

struct EmptyView;

impl Render for EmptyView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        return div().size_full().bg(rgb(0xFF_FF_FF_FF));
    }
}

fn gpui_mine() -> std::process::ExitCode {
    gpui::Application::new().run(|context: &mut gpui::App| {
        context
            .on_window_closed(|cx| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();

        let bounds = Bounds::centered(None, size(px(600.), px(600.)), context);
        context
            .open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                |_window, context| {
                    return context.new(|_| EmptyView);
                },
            )
            .unwrap();
        context.activate(true);
    });
    return ExitCode::SUCCESS;
}

fn main() -> std::process::ExitCode {
    //return datamine();
    return gpui_mine();
}
