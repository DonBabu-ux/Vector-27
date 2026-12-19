//! Modular integer arithmetic.
//!
//! [`Modular`] operates on residues in `[0, modulus)`. Addition and
//! multiplication take `O(1)` time and space. Modular exponentiation takes
//! `O(log exponent)` multiplications. Modular inversion uses the extended
//! Euclidean algorithm in `O(log modulus)` time.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Error for invalid modular arithmetic parameters.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
pub enum ModularError {
    /// The modulus must be greater than one.
    #[error("modulus must be greater than one")]
    InvalidModulus,
    /// The requested inverse does not exist.
    #[error("the requested residue is not invertible modulo this modulus")]
    NonInvertible,
}

/// Arithmetic modulo an arbitrary `u64` modulus.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub struct Modular {
    modulus: u64,
}

impl Modular {
    /// Creates a modular arithmetic context.
    ///
    /// # Errors
    ///
    /// Returns [`ModularError::InvalidModulus`] when `modulus < 2`.
    pub fn new(modulus: u64) -> Result<Self, ModularError> {
        if modulus < 2 {
            Err(ModularError::InvalidModulus)
        } else {
            Ok(Self { modulus })
        }
    }

    /// Returns the modulus.
    #[must_use]
    pub const fn modulus(self) -> u64 {
        self.modulus
    }

    /// Reduces an integer to its canonical residue.
    #[must_use]
    pub const fn reduce(self, value: u64) -> u64 {
        value % self.modulus
    }

    /// Adds two residues.
    #[must_use]
    pub fn add(self, left: u64, right: u64) -> u64 {
        ((u128::from(left) + u128::from(right)) % u128::from(self.modulus)) as u64
    }

    /// Subtracts two residues.
    #[must_use]
    pub fn subtract(self, left: u64, right: u64) -> u64 {
        let left = self.reduce(left);
        let right = self.reduce(right);
        if left >= right {
            left - right
        } else {
            self.modulus - (right - left)
        }
    }

    /// Multiplies two residues.
    #[must_use]
    pub fn multiply(self, left: u64, right: u64) -> u64 {
        ((u128::from(self.reduce(left)) * u128::from(self.reduce(right)))
            % u128::from(self.modulus)) as u64
    }

    /// Raises a residue to an integer power.
    #[must_use]
    pub fn power(self, base: u64, exponent: u64) -> u64 {
        let mut base = self.reduce(base);
        let mut result = 1_u64;
        let mut exponent = exponent;
        while exponent > 0 {
            if exponent & 1 == 1 {
                result = self.multiply(result, base);
            }
            exponent >>= 1;
            if exponent > 0 {
                base = self.multiply(base, base);
            }
        }
        result
    }

    /// Computes a modular inverse with the extended Euclidean algorithm.
    ///
    /// # Errors
    ///
    /// Returns [`ModularError::NonInvertible`] if the residue is not coprime
    /// to the modulus.
    pub fn inverse(self, value: u64) -> Result<u64, ModularError> {
        let modulus = i128::from(self.modulus);
        let mut old_r = modulus;
        let mut r = i128::from(self.reduce(value));
        let mut old_t = 0_i128;
        let mut t = 1_i128;

        while r != 0 {
            let quotient = old_r / r;
            (old_r, r) = (r, old_r - quotient * r);
            (old_t, t) = (t, old_t - quotient * t);
        }

        if old_r != 1 {
            return Err(ModularError::NonInvertible);
        }
        let inverse = old_t.rem_euclid(modulus);
        Ok(inverse as u64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_zero_modulus() {
        assert_eq!(Modular::new(0), Err(ModularError::InvalidModulus));
        assert_eq!(Modular::new(1), Err(ModularError::InvalidModulus));
    }

    #[test]
    fn inverse_matches_known_value() {
        let modular = Modular::new(17).expect("valid modulus");
        assert_eq!(modular.inverse(5), Ok(7));
        assert_eq!(modular.inverse(0), Err(ModularError::NonInvertible));
    }

    #[test]
    fn arithmetic_reduces_results() {
        let modular = Modular::new(17).expect("valid modulus");
        assert_eq!(modular.add(16, 2), 1);
        assert_eq!(modular.subtract(1, 2), 16);
        assert_eq!(modular.multiply(16, 16), 1);
        assert_eq!(modular.power(3, 4), 13);
    }
}
