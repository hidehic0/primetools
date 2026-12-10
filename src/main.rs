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
    /// Test whether N is prime.
    #[command(name = "isprime")]
    IsPrime(cmd::is_prime::IsPrime),
    /// Find the maximum number of prime factors among integers less than or equal to N.
    #[command(name = "prime-factor-count-max")]
    PrimeFactorCountMax(cmd::prime_factor_count_max::PrimeFactorCountMax),
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Command::Completion(command) => command.run(),
        Command::Count(command) => command.run(),
        Command::List(command) => command.run(),
        Command::IsPrime(command) => command.run(),
        Command::PrimeFactorCountMax(command) => command.run(),
    }
}
