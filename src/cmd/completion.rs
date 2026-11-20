use clap::{Args, CommandFactory};
use clap_complete::{Shell, generate};

use crate::Cli;

#[derive(Debug, Args)]
pub struct Completion {
    /// Shell to generate completions for.
    #[arg(value_enum)]
    shell: Shell,
}

impl Completion {
    pub fn run(self) {
        let mut command = Cli::command();
        generate(self.shell, &mut command, "primetools", &mut std::io::stdout());
    }
}

