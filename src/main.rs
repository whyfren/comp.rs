
use std::env::args;

use comp_rs::comp::CompError;
use gui::gui_run;
use cli::cli_run;

use clap::Parser;
use cli::{Cli, Commands};

pub mod cli;
pub mod gui;


fn main() -> Result<(), CompError> {

    let cli = Cli::parse();

    match cli.command {
        None => gui_run(),
        Some(Commands::Scan { path, mode, level }) => {
            if let Err(e) = cli::cli_run(path, mode, level) {
                eprintln!("Error: {:?}", e);
            }
        }
    }
    Ok(())
}