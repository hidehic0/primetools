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
    /// Generate shell completions.
    Completion(cmd::completion::Completion),
    /// Count the prime numbers less than or equal to N.
    Count(cmd::count::Count),
    /// List the prime numbers less than or equal to N.
    List(cmd::list::List),
    /// Find the maximum number of prime factors among integers less than or equal to N.
    #[command(name = "omega-max")]
    OmegaMax(cmd::omega_max::OmegaMax),
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Command::Completion(command) => command.run(),
        Command::Count(command) => command.run(),
        Command::List(command) => command.run(),
        Command::OmegaMax(command) => command.run(),
    }
}
