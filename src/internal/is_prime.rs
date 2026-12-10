fn mod_pow(mut base: u64, mut exponent: u64, modulus: u64) -> u64 {
    let mut result = 1;
    while exponent > 0 {
        if exponent & 1 == 1 {
            result = mod_mul(result, base, modulus);
        }
        base = mod_mul(base, base, modulus);
        exponent >>= 1;
    }
    result
}

fn mod_mul(left: u64, right: u64, modulus: u64) -> u64 {
    ((left as u128 * right as u128) % modulus as u128) as u64
}

/// Returns whether `n` is prime, using deterministic Miller–Rabin for `u64`.
pub fn is_prime(n: u64) -> bool {
    if n < 2 {
        return false;
    }

    for prime in [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37] {
        if n == prime {
            return true;
        }
        if n % prime == 0 {
            return false;
        }
    }

    let mut d = n - 1;
    let s = d.trailing_zeros();
    d >>= s;

    // This set of bases makes Miller–Rabin deterministic for every u64 input.
    for base in [2_u64, 325, 9_375, 28_178, 450_775, 9_780_504, 1_795_265_022] {
        let base = base % n;
        if base == 0 {
            continue;
        }

        let mut x = mod_pow(base, d, n);
        if x == 1 || x == n - 1 {
            continue;
        }

        let mut witness = true;
        for _ in 1..s {
            x = mod_mul(x, x, n);
            if x == n - 1 {
                witness = false;
                break;
            }
        }
        if witness {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::is_prime;

    #[test]
    fn identifies_values_below_two_as_composite() {
        assert!(!is_prime(0));
        assert!(!is_prime(1));
    }

    #[test]
    fn identifies_small_primes_and_composites() {
        for prime in [2, 3, 5, 97] {
            assert!(is_prime(prime), "{prime} should be prime");
        }

        for composite in [4, 9, 25, 100] {
            assert!(!is_prime(composite), "{composite} should be composite");
        }
    }

    #[test]
    fn rejects_strong_pseudoprimes() {
        // These pass several small Miller-Rabin bases, so they catch
        // implementations that use too few fixed bases for the u64 range.
        for composite in [3_215_031_751, 3_825_123_056_546_413_051] {
            assert!(!is_prime(composite), "{composite} should be composite");
        }
    }

    #[test]
    fn handles_values_near_the_u64_limit() {
        assert!(is_prime(18_446_744_073_709_551_557));
        assert!(!is_prime(u64::MAX));
    }
}
