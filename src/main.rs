//! # Program Entry Point
//!
//! Defines acceptable CLI arguments and dispatches to main_handler.rs

use ansi_term::Color::*;
use clap::{builder::styling::*, Parser, Subcommand};
use std::path::PathBuf;
mod util;

use aonav::main_handler as mh;
use aonav::menu;
use indexmap::IndexMap;
use aograph as ao;

use aonav::partition_navigation as pn;
//use crate::util;

use std::env;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let graph_path = PathBuf::from(args[0].clone());
    let mut graph = mh::load_ao(&graph_path);
    ao::algo::reduce(&mut graph);
    let mut map: IndexMap<String, pn::Class> = IndexMap::new();
    for i in 2..args.len() {
        let pair : Vec<&str> = args[i].split(" ").collect();
        println!("pair of 1: {}", pair[1]);
        let label_class = match pair[1] {
            "A!" => pn::Class::True { force_use: true, assume: Some(true), },
            "A" => pn::Class::True { force_use: false, assume: Some(true), },
            "T!" => pn::Class::True { force_use: true, assume: Some(false), },
            "T" => pn::Class::True { force_use: false, assume: Some(false), },
            "F" => pn::Class::False,
            "?" => pn::Class::Unknown,
            _ => pn::Class::Unseen
        };
        map.insert(pair[0].to_string(), label_class);
        println!("set {} to {:?}", pair[0].to_string(), label_class);
    }
    let prov = match args[1].as_str() {
        "Random" => menu::Provider::Random,
        "CutRel" => menu::Provider::SufficiencySeekerRelevant,
        "Cut" => menu::Provider::SufficiencySeeker,
        "MIG" => menu::Provider::MaxInfoGain,
        "MIGR" => menu::Provider::MaxInfoGainRelevant,
        _ => menu::Provider::Random
    };
    println!("set prov to {:?}", prov);

    let start = pn::Exp::from_labels(graph, map).unwrap();
    let providers: &Vec<menu::Provider> = &vec![prov];
    let optional_start = Some(&start.clone());

    let provider = pbn::CompoundProvider::new(
        providers
            .iter()
            .map(|p| p.provider(optional_start))
            .collect(),
    );

    let checker = pn::oracle::Sufficient::new();

    let mut controller = pbn::Controller::new(
        aonav::util::Timer::infinite(),
        provider,
        checker,
        start,
        true,
    );

    let valid = controller.valid();
    if (valid) {
        println!("Valid!");
        return;
    }

    let provider = pbn::CompoundProvider::new(
        providers
            .iter()
            .map(|p| p.provider(optional_start))
            .collect(),
    );

    let options = controller.provide().ok().unwrap();
    let exp = controller.working_expression();

    println!("options len : {}", options.len());

    for (i, option) in options.iter().cloned().enumerate() {
                let option_string =
                    format!("{}", option.show(&exp));
                println!("  {}) {}", i + 1, option_string);
            }
   /* env_logger::init();

    let cli = Cli::parse();

    let result = cli.command.handle();

    match result {
        Ok(()) => (),
        Err(e) => {
            eprintln!("{}", e);
            std::process::exit(1)
        }
    }*/
}

