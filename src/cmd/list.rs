use clap::{Args, ValueEnum};

use crate::internal::get_primes::get_primes;

#[derive(Clone, Copy, Debug, Default, ValueEnum)]
enum Brackets {
    #[default]
    None,
    Curly,
    Square,
}

impl Brackets {
    fn pair(self) -> (&'static str, &'static str) {
        match self {
            Self::None => ("", ""),
            Self::Curly => ("{", "}"),
            Self::Square => ("[", "]"),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, ValueEnum)]
enum Space {
    #[default]
    Space,
    Comma,
    Line,
}

impl Space {
    fn separator(self) -> &'static str {
        match self {
            Self::Space => " ",
            Self::Comma => ", ",
            Self::Line => "\n",
        }
    }
}

fn format_primes(n: usize, brackets: Brackets, space: Space) -> String {
    let (left, right) = brackets.pair();
    let primes = get_primes(n)
        .into_iter()
        .map(|prime| prime.to_string())
        .collect::<Vec<_>>()
        .join(space.separator());

    format!("{left}{primes}{right}")
}

#[derive(Debug, Args)]
pub struct List {
    /// Upper limit for listing prime numbers.
    n: usize,

    /// Brackets around the output: none, curly, or square.
    #[arg(short, long, value_enum, default_value = "none")]
    brackets: Brackets,

    /// Separator between prime numbers: space, comma, or line.
    #[arg(short, long, value_enum, default_value = "space")]
    space: Space,
}

impl List {
    pub fn run(self) {
        println!("{}", format_primes(self.n, self.brackets, self.space));
    }
}

#[cfg(test)]
mod tests {
    use super::{Brackets, Space, format_primes};

    #[test]
    fn formats_primes_with_default_style() {
        assert_eq!(format_primes(10, Brackets::None, Space::Space), "2 3 5 7");
    }

    #[test]
    fn formats_brackets_and_comma_separator() {
        assert_eq!(format_primes(7, Brackets::Curly, Space::Comma), "{2, 3, 5, 7}");
        assert_eq!(format_primes(5, Brackets::Square, Space::Comma), "[2, 3, 5]");
    }

    #[test]
    fn line_separator_places_each_prime_on_its_own_line() {
        assert_eq!(format_primes(7, Brackets::None, Space::Line), "2\n3\n5\n7");
    }

    #[test]
    fn empty_prime_list_still_applies_brackets() {
        assert_eq!(format_primes(1, Brackets::Square, Space::Space), "[]");
        assert_eq!(format_primes(1, Brackets::None, Space::Comma), "");
    }
}
