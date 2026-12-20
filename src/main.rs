use std::env;
use std::process;

use bonsai::app::{self, CliAction};
use bonsai::terminal;

fn main() {
    let config = match app::parse_args(env::args().skip(1)) {
        Ok(CliAction::Run(cfg)) => cfg,
        Ok(CliAction::ShowHelp) => {
            app::print_help();
            return;
        }
        Ok(CliAction::ShowVersion) => {
            app::print_version();
            return;
        }
        Ok(CliAction::ListPalettes) => {
            app::print_palettes();
            return;
        }
        Ok(CliAction::ListStyles) => {
            app::print_styles();
            return;
        }
        Err(msg) => {
            eprintln!("Error: {}", msg);
            process::exit(1);
        }
    };

    if let Err(err) = app::run(config) {
        terminal::restore_terminal();
        eprintln!("Runtime error: {}", err);
        process::exit(1);
    }
}
