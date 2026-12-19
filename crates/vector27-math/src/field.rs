//! Prime-field arithmetic.
//!
//! [`Fp61`] implements the finite field `GF(2^61 - 1)`. The modulus
//! `2^61 - 1` is prime. Addition and multiplication take `O(1)` time and
//! space. Inversion uses Fermat's little theorem and takes `O(log p)` field
//! multiplications (`O(1)` additional space).

use core::ops::{Add, Mul, Neg, Sub};
use serde::{Deserialize, Serialize};
use std::fmt;

/// Interface required by generic polynomial and matrix algorithms.
pub trait Field:
    Copy
    + Clone
    + fmt::Debug
    + Eq
    + PartialEq
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Sized
    + 'static
{
    /// Additive identity.
    const ZERO: Self;
    /// Multiplicative identity.
    const ONE: Self;

    /// Multiplicative inverse, or `None` for zero.
    fn inverse(self) -> Option<Self>;

    /// Additive inverse.
    fn negate(self) -> Self;

    /// Converts a small non-negative integer into a field element.
    fn from_u64(value: u64) -> Self;

    /// Exponentiation by square-and-multiply.
    fn power(self, exponent: u64) -> Self {
        let mut base = self;
        let mut result = Self::ONE;
        let mut exponent = exponent;
        while exponent > 0 {
            if exponent & 1 == 1 {
                result = result * base;
            }
            exponent >>= 1;
            if exponent > 0 {
                base = base * base;
            }
        }
        result
    }
}

/// Element of `GF(2^61 - 1)`.
///
/// The canonical representation is an integer in `[0, 2^61 - 2]`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Fp61(u64);

impl Fp61 {
    /// Field modulus, `2^61 - 1`.
    pub const MODULUS: u64 = (1_u64 << 61) - 1;

    /// Constructs a canonical field element.
    ///
    /// # Errors
    ///
    /// Returns `None` when `value >= MODULUS`.
    #[must_use]
    pub const fn new(value: u64) -> Option<Self> {
        if value < Self::MODULUS {
            Some(Self(value))
        } else {
            None
        }
    }

    /// Constructs the canonical element without a runtime check.
    ///
    /// # Safety
    ///
    /// The caller must guarantee `value < Self::MODULUS`.
    #[must_use]
    pub const fn new_unchecked(value: u64) -> Self {
        debug_assert!(value < Self::MODULUS);
        Self(value)
    }

    /// Returns the canonical integer representation.
    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }
}

impl Add for Fp61 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        let sum = self.0 + rhs.0;
        Self(if sum >= Self::MODULUS {
            sum - Self::MODULUS
        } else {
            sum
        })
    }
}

impl Sub for Fp61 {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self(if self.0 >= rhs.0 {
            self.0 - rhs.0
        } else {
            Self::MODULUS - (rhs.0 - self.0)
        })
    }
}

impl Mul for Fp61 {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        let product = (u128::from(self.0) * u128::from(rhs.0)) % u128::from(Self::MODULUS);
        Self(product as u64)
    }
}

impl Neg for Fp61 {
    type Output = Self;

    fn neg(self) -> Self::Output {
        if self.0 == 0 {
            self
        } else {
            Self(Self::MODULUS - self.0)
        }
    }
}

impl Field for Fp61 {
    const ZERO: Self = Self(0);
    const ONE: Self = Self(1);

    fn inverse(self) -> Option<Self> {
        if self.0 == 0 {
            None
        } else {
            Some(self.power(Self::MODULUS - 2))
        }
    }

    fn negate(self) -> Self {
        -self
    }

    fn from_u64(value: u64) -> Self {
        Self(value % Self::MODULUS)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_noncanonical_values() {
        assert!(Fp61::new(Fp61::MODULUS).is_none());
        assert!(Fp61::new(Fp61::MODULUS - 1).is_some());
    }

    #[test]
    fn inverse_round_trips() {
        for value in [1_u64, 2, 17, 1_000_003, Fp61::MODULUS - 1] {
            let element = Fp61::new(value).expect("canonical");
            let inverse = element.inverse().expect("nonzero inverse");
            assert_eq!(element * inverse, Fp61::ONE);
        }
        assert_eq!(Fp61::ZERO.inverse(), None);
    }

    #[test]
    fn addition_wraps_at_modulus() {
        let max = Fp61::new(Fp61::MODULUS - 1).expect("canonical");
        assert_eq!(max + Fp61::ONE, Fp61::ZERO);
        assert_eq!(Fp61::ZERO - Fp61::ONE, max);
    }
}
