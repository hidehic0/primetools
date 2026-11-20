use clap::{Parser, Subcommand};

mod cmd;
mod internal;

#[derive(Debug, Parser)]
#[command(name = "primetools", version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Count the prime numbers less than or equal to N.
    Count(cmd::count::Count),
    /// List the prime numbers less than or equal to N.
    List(cmd::list::List),
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Command::Count(command) => command.run(),
        Command::List(command) => command.run(),
    }
}
