use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(name = "primetools", version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {}

fn main() {
    let cli = Cli::parse();

    match cli.command {}
}
