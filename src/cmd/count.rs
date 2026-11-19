use clap::Args;

use crate::internal::get_primes::get_primes;

fn count_primes(n: usize) -> usize {
    get_primes(n).len()
}

#[derive(Debug, Args)]
pub struct Count {
    /// Upper limit for counting prime numbers.
    n: usize,
}

impl Count {
    pub fn run(self) {
        println!("{}", count_primes(self.n));
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn count_uses_the_inclusive_upper_limit() {
        assert_eq!(super::count_primes(10), 4);
        assert_eq!(super::count_primes(2), 1);
    }

    #[test]
    fn count_is_zero_below_two() {
        assert_eq!(super::count_primes(1), 0);
    }
}
