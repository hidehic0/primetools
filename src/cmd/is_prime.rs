use clap::Args;

use crate::internal::is_prime::is_prime;

#[derive(Debug, Args)]
pub struct IsPrime {
    /// Integer to test for primality.
    n: u64,
}

impl IsPrime {
    pub fn run(self) {
        println!("{}", is_prime(self.n));
    }
}
