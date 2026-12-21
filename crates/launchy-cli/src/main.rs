mod commands;
mod context;
mod output;

use clap::{Parser, Subcommand};
use context::Context;
use launchy_core::Result;
use std::process::ExitCode;

#[derive(Debug, Parser)]
#[command(name = "launchy", version, about = "Launchy game library manager")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    Add {
        title: String,
        executable: String,
    },
    List {
        #[arg(long)]
        json: bool,
    },
    Launch {
        id: String,
    },
    Download {
        remote_id: String,
        title: String,
        file_name: String,
        #[arg(long)]
        destination: Option<String>,
    },
    Doctor,
    GameCheck {
        executable: String,
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("launchy: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();
    let context = Context::new()?;
    match cli.command {
        Command::Add { title, executable } => {
            commands::library::add::run(&context, title, executable)
        }
        Command::List { json } => commands::library::list::run(&context, json),
        Command::Launch { id } => commands::library::launch::run(&context, id),
        Command::Download {
            remote_id,
            title,
            file_name,
            destination,
        } => commands::system::download::run(&context, remote_id, title, file_name, destination),
        Command::Doctor => commands::system::doctor::run(&context),
        Command::GameCheck { executable, args } => {
            commands::system::gamecheck::run(&context, executable, args)
        }
    }
}
