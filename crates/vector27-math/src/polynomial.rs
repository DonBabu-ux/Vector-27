//! Dense univariate polynomial arithmetic over a finite field.
//!
//! Coefficients are stored from lowest to highest degree. Addition and
//! subtraction take `O(max(n, m))` time and space. Multiplication takes
//! `O(nm)` time and `O(n + m)` output space. Polynomial division takes
//! `O(nm)` time for divisor and dividend degrees `n` and `m`.

use crate::field::Field;
use core::ops::{Add, Mul, Neg, Sub};
use serde::{Deserialize, Serialize};

/// A dense univariate polynomial over a field.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(bound(
    serialize = "F: serde::Serialize",
    deserialize = "F: serde::Deserialize<'de>"
))]
pub struct Polynomial<F> {
    coefficients: Vec<F>,
}

impl<F> Polynomial<F>
where
    F: Field,
{
    /// Constructs a polynomial and removes zero high-degree coefficients.
    #[must_use]
    pub fn from_coefficients(coefficients: Vec<F>) -> Self {
        let mut polynomial = Self { coefficients };
        polynomial.normalize();
        polynomial
    }

    /// Constructs the zero polynomial.
    #[must_use]
    pub fn zero() -> Self {
        Self {
            coefficients: vec![F::ZERO],
        }
    }

    /// Constructs a constant polynomial.
    #[must_use]
    pub fn constant(value: F) -> Self {
        Self {
            coefficients: vec![value],
        }
    }

    /// Returns coefficients from lowest to highest degree.
    #[must_use]
    pub fn coefficients(&self) -> &[F] {
        &self.coefficients
    }

    /// Returns the degree, or `None` for the zero polynomial.
    #[must_use]
    pub fn degree(&self) -> Option<usize> {
        if self.coefficients.len() == 1 && self.coefficients[0] == F::ZERO {
            None
        } else {
            Some(self.coefficients.len() - 1)
        }
    }

    /// Returns the leading coefficient, or `None` for zero.
    #[must_use]
    pub fn leading_coefficient(&self) -> Option<F> {
        self.degree().map(|degree| self.coefficients[degree])
    }

    /// Evaluates the polynomial at a field element using Horner's method.
    ///
    /// Time and additional space are `O(degree)`.
    #[must_use]
    pub fn evaluate(&self, point: F) -> F {
        self.coefficients
            .iter()
            .rev()
            .fold(F::ZERO, |accumulator, coefficient| {
                accumulator * point + *coefficient
            })
    }

    /// Computes the formal derivative.
    #[must_use]
    pub fn derivative(&self) -> Self {
        if self.coefficients.len() <= 1 {
            return Self::zero();
        }
        let mut coefficients = Vec::with_capacity(self.coefficients.len() - 1);
        for (index, coefficient) in self.coefficients.iter().enumerate().skip(1) {
            coefficients.push(*coefficient * F::from_u64(index as u64));
        }
        let mut result = Self { coefficients };
        result.normalize();
        result
    }

    /// Divides by a nonzero polynomial, returning quotient and remainder.
    ///
    /// # Errors
    ///
    /// Returns `None` when the divisor is zero.
    #[must_use]
    pub fn divmod(&self, divisor: &Self) -> Option<(Self, Self)> {
        let divisor_lead = divisor.leading_coefficient()?;
        let divisor_inverse = divisor_lead.inverse()?;
        let mut remainder = self.clone();
        let quotient_length = match (self.degree(), divisor.degree()) {
            (Some(dividend_degree), Some(divisor_degree)) if dividend_degree >= divisor_degree => {
                dividend_degree - divisor_degree + 1
            }
            _ => 1,
        };
        let mut quotient = Self {
            coefficients: vec![F::ZERO; quotient_length],
        };

        while remainder.degree().is_some() && remainder.degree() >= divisor.degree() {
            let degree_difference =
                remainder.degree().expect("checked") - divisor.degree().expect("nonzero");
            let lead = remainder.leading_coefficient().expect("nonzero");
            let factor = lead * divisor_inverse;
            quotient.coefficients[degree_difference] =
                quotient.coefficients[degree_difference] + factor;
            for (offset, coefficient) in divisor.coefficients.iter().enumerate() {
                let target = offset + degree_difference;
                remainder.coefficients[target] =
                    remainder.coefficients[target] - factor * *coefficient;
            }
            remainder.normalize();
        }

        quotient.normalize();
        Some((quotient, remainder))
    }

    /// Returns the monic polynomial with the same nonconstant coefficients.
    #[must_use]
    pub fn monic(&self) -> Option<Self> {
        let lead = self.leading_coefficient()?;
        let inverse = lead.inverse()?;
        let mut result = self.clone();
        for coefficient in &mut result.coefficients {
            *coefficient = *coefficient * inverse;
        }
        Some(result)
    }

    fn normalize(&mut self) {
        while self.coefficients.len() > 1 && self.coefficients.last().copied() == Some(F::ZERO) {
            self.coefficients.pop();
        }
        if self.coefficients.is_empty() {
            self.coefficients.push(F::ZERO);
        }
    }
}

impl<F> Add for Polynomial<F>
where
    F: Field,
{
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        let length = self.coefficients.len().max(rhs.coefficients.len());
        let mut coefficients = Vec::with_capacity(length);
        for index in 0..length {
            coefficients.push(
                self.coefficients.get(index).copied().unwrap_or(F::ZERO)
                    + rhs.coefficients.get(index).copied().unwrap_or(F::ZERO),
            );
        }
        let mut result = Self { coefficients };
        result.normalize();
        result
    }
}

impl<F> Sub for Polynomial<F>
where
    F: Field,
{
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        let length = self.coefficients.len().max(rhs.coefficients.len());
        let mut coefficients = Vec::with_capacity(length);
        for index in 0..length {
            coefficients.push(
                self.coefficients.get(index).copied().unwrap_or(F::ZERO)
                    - rhs.coefficients.get(index).copied().unwrap_or(F::ZERO),
            );
        }
        let mut result = Self { coefficients };
        result.normalize();
        result
    }
}

impl<F> Neg for Polynomial<F>
where
    F: Field,
{
    type Output = Self;

    fn neg(self) -> Self::Output {
        let mut result = self;
        for coefficient in &mut result.coefficients {
            *coefficient = coefficient.negate();
        }
        result
    }
}

impl<F> Mul for Polynomial<F>
where
    F: Field,
{
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        if self.degree().is_none() || rhs.degree().is_none() {
            return Self::zero();
        }
        let mut coefficients = vec![F::ZERO; self.coefficients.len() + rhs.coefficients.len() - 1];
        for (left_index, left) in self.coefficients.iter().enumerate() {
            for (right_index, right) in rhs.coefficients.iter().enumerate() {
                coefficients[left_index + right_index] =
                    coefficients[left_index + right_index] + *left * *right;
            }
        }
        let mut result = Self { coefficients };
        result.normalize();
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field::Fp61;

    fn field(value: u64) -> Fp61 {
        Fp61::new(value).expect("canonical")
    }

    #[test]
    fn multiplies_and_evaluates() {
        let left = Polynomial::from_coefficients(vec![field(1), field(2), field(3)]);
        let right = Polynomial::from_coefficients(vec![field(4), field(5)]);
        let product = left * right;
        assert_eq!(
            product.coefficients(),
            &[field(4), field(13), field(22), field(15)]
        );
        assert_eq!(product.evaluate(field(2)), field(238));
    }

    #[test]
    fn divides_with_remainder() {
        let dividend = Polynomial::from_coefficients(vec![field(1), field(0), field(0), field(1)]);
        let divisor = Polynomial::from_coefficients(vec![field(1), field(1)]);
        let (quotient, remainder) = dividend.divmod(&divisor).expect("nonzero divisor");
        let minus_one = field(0) - field(1);
        assert_eq!(quotient.coefficients(), &[field(1), minus_one, field(1)]);
        assert_eq!(remainder.coefficients(), &[field(0)]);
        assert_eq!(quotient.clone() * divisor + remainder, dividend);
    }

    #[test]
    fn derivative_uses_formal_coefficients() {
        let polynomial = Polynomial::from_coefficients(vec![field(5), field(7), field(9)]);
        assert_eq!(
            polynomial.derivative().coefficients(),
            &[field(7), field(18)]
        );
    }
}
