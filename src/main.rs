use clap::{Command, CommandFactory, Parser};
use clap_complete::CompleteEnv;
use color_eyre::Section;
use color_eyre::owo_colors::OwoColorize;

mod branches;
mod command;
mod complete;
mod config;
mod init;
mod list;
mod remove;
mod setup;
mod switch;
mod sync;

use crate::command::Cli;
use crate::complete::complete;
use crate::init::init;
use crate::list::list;
use crate::remove::remove;
use crate::setup::setup;
use crate::switch::switch;
use crate::sync::sync;

fn command() -> Command {
    let mut cmd = Cli::command();
    cmd.set_bin_name("gwt");
    cmd
}

fn main() {
    CompleteEnv::with_factory(command).complete();

    let command = Cli::parse();

    let result = match command {
        Cli::Switch(x) => switch(x),
        Cli::Sync(x) => sync(x),
        Cli::Remove(x) => remove(x),
        Cli::List => list(),
        Cli::Init(x) => init(x),
        Cli::Setup => setup(),
        Cli::Complete(x) => {
            complete(x);
            Ok(())
        }
    };

    if let Err(e) = result {
        eprintln!("{} {e}", "Error:".red().bold());

        if let Some(source) = e.source() {
            eprintln!("{source}");
        }

        std::process::exit(1);
    }
}
