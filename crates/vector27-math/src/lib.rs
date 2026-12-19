//! Mathematical laboratory primitives for AETHERYX.
//!
//! **RESEARCH ONLY.** These routines are designed for transparent, reproducible
//! mathematical experiments. They are not constant-time by default and must
//! not be used directly to process production secrets.
//!
//! # Domains and complexity
//!
//! * [`field::Fp61`] is the prime field with modulus `2^61 - 1`.
//! * [`modular::Modular`] performs arithmetic modulo an arbitrary `u64`.
//! * [`polynomial::Polynomial`] uses dense, low-degree-first coefficients.
//! * [`matrix::Matrix`] uses row-major storage.
//! * [`multivariate::MultivariatePolynomial`] uses sparse monomials.
//!
//! Operation complexity and preconditions are documented on each type.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod field;
pub mod linear;
pub mod matrix;
pub mod modular;
pub mod multivariate;
pub mod polynomial;

pub use field::{Field, Fp61};
pub use linear::LinearTransformation;
pub use matrix::{Matrix, RowReduction, Vector};
pub use modular::Modular;
pub use multivariate::{MultivariatePolynomial, QuadraticForm};
pub use polynomial::Polynomial;
