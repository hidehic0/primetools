/// Returns all prime numbers less than or equal to `n`.
pub fn get_primes(n: usize) -> Vec<usize> {
    if n < 2 {
        return Vec::new();
    }

    let mut is_prime = vec![true; n + 1];
    is_prime[0] = false;
    is_prime[1] = false;

    let mut candidate = 2;
    while candidate <= n / candidate {
        if is_prime[candidate] {
            let mut multiple = candidate * candidate;
            while multiple <= n {
                is_prime[multiple] = false;
                multiple += candidate;
            }
        }
        candidate += 1;
    }

    is_prime
        .into_iter()
        .enumerate()
        .filter_map(|(number, prime)| prime.then_some(number))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::get_primes;

    #[test]
    fn returns_no_primes_below_two() {
        assert_eq!(get_primes(0), vec![]);
        assert_eq!(get_primes(1), vec![]);
    }

    #[test]
    fn includes_two_and_handles_small_limits() {
        assert_eq!(get_primes(2), vec![2]);
        assert_eq!(get_primes(3), vec![2, 3]);
    }

    #[test]
    fn returns_primes_up_to_and_including_limit() {
        assert_eq!(get_primes(10), vec![2, 3, 5, 7]);
        assert_eq!(get_primes(30), vec![2, 3, 5, 7, 11, 13, 17, 19, 23, 29]);
    }
}
