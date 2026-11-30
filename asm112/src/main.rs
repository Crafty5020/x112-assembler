mod assembly_parser;

use assembly_parser::{AssemblyParser};
use std::path::PathBuf;
use clap::Parser;

fn main() {
    // Parse the args
    let args = Cli::parse();

    // Parse Input Files
    let mut parser = AssemblyParser::default();
    for i in args.inputs {
        parser.parse_file(&i);
    }
}

/// A program to assemble to x112 Arch
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Cli {
    /// Files to be assembled
    #[arg(num_args = 1..)]
    inputs: Vec<PathBuf>,

    #[arg(short, long, default_value_t = false)]
    verbose: bool
}