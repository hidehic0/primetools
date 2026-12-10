use clap::Args;

/// Returns the maximum number of distinct prime factors among positive
/// integers less than or equal to `n`.
fn prime_factor_count_max(n: u64) -> u32 {
    const PRIMES: [u64; 16] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53];

    let mut product = 1_u64;
    let mut count = 0;

    // The smallest number with `count` distinct prime factors is the product
    // of the first `count` primes. Compare before multiplying to avoid overflow.
    for prime in PRIMES {
        if product > n / prime {
            break;
        }
        product *= prime;
        count += 1;
    }

    count
}

#[derive(Debug, Args)]
pub struct PrimeFactorCountMax {
    /// Upper limit for counting prime factors.
    n: u64,
}

impl PrimeFactorCountMax {
    pub fn run(self) {
        println!("{}", prime_factor_count_max(self.n));
    }
}

#[cfg(test)]
mod tests {
    use super::prime_factor_count_max;

    #[test]
    fn handles_small_limits() {
        assert_eq!(prime_factor_count_max(0), 0);
        assert_eq!(prime_factor_count_max(1), 0);
        assert_eq!(prime_factor_count_max(2), 1);
        assert_eq!(prime_factor_count_max(3), 1);
    }

    #[test]
    fn counts_distinct_prime_factors_and_respects_product_boundaries() {
        assert_eq!(prime_factor_count_max(5), 1);
        assert_eq!(prime_factor_count_max(6), 2);
        assert_eq!(prime_factor_count_max(29), 2);
        assert_eq!(prime_factor_count_max(30), 3);
        assert_eq!(prime_factor_count_max(210), 4);
    }

    #[test]
    fn handles_the_u64_limit_without_overflow() {
        assert_eq!(prime_factor_count_max(u64::MAX), 15);
    }
}

