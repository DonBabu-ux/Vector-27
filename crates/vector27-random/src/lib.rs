//! Randomness sources with an explicit laboratory/security boundary.
//!
//! **RESEARCH ONLY.** [`LabRng`] is a deterministic ChaCha20-based stream for
//! reproducible mathematical experiments. It is not suitable for generating
//! production secrets. [`generate_os_seed`] uses the operating system CSPRNG
//! and is intended only to create a fresh experiment seed.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

use rand::{Rng, RngCore};
use rand_chacha::ChaCha20Rng;
use rand_core::{Error as RandCoreError, OsRng, SeedableRng};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use vector27_math::{Fp61, Matrix, Vector};

/// Error produced while creating an operating-system seed.
#[derive(Debug, Error)]
pub enum SeedError {
    /// The operating system random source failed.
    #[error("operating-system random source failed: {0}")]
    Os(#[source] RandCoreError),
    /// A hexadecimal seed was malformed.
    #[error("seed must contain exactly 32 bytes encoded as 64 hexadecimal characters")]
    InvalidEncoding,
}

/// A 32-byte experiment seed with canonical hexadecimal serialization.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Seed([u8; 32]);

impl Seed {
    /// Constructs a seed from bytes.
    #[must_use]
    pub const fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    /// Returns raw bytes.
    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    /// Parses a 64-character hexadecimal seed.
    ///
    /// # Errors
    ///
    /// Returns [`SeedError::InvalidEncoding`] for malformed or wrong-length
    /// input.
    pub fn from_hex(text: &str) -> Result<Self, SeedError> {
        if text.len() != 64 {
            return Err(SeedError::InvalidEncoding);
        }
        let bytes = hex::decode(text).map_err(|_| SeedError::InvalidEncoding)?;
        let bytes: [u8; 32] = bytes.try_into().map_err(|_| SeedError::InvalidEncoding)?;
        Ok(Self(bytes))
    }

    /// Returns canonical lowercase hexadecimal.
    #[must_use]
    pub fn to_hex(self) -> String {
        hex::encode(self.0)
    }
}

impl core::fmt::Debug for Seed {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter.debug_tuple("Seed").field(&self.to_hex()).finish()
    }
}

impl Serialize for Seed {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_hex())
    }
}

impl<'de> Deserialize<'de> for Seed {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let text = String::deserialize(deserializer)?;
        Self::from_hex(&text).map_err(serde::de::Error::custom)
    }
}

/// Deterministic randomness for reproducible laboratory experiments only.
#[derive(Clone)]
pub struct LabRng {
    inner: ChaCha20Rng,
}

impl core::fmt::Debug for LabRng {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_struct("LabRng")
            .field("purpose", &"RESEARCH ONLY")
            .finish_non_exhaustive()
    }
}

impl LabRng {
    /// Constructs a deterministic stream from a seed.
    #[must_use]
    pub fn from_seed(seed: Seed) -> Self {
        Self {
            inner: ChaCha20Rng::from_seed(*seed.as_bytes()),
        }
    }

    /// Constructs a deterministic stream from a hexadecimal seed.
    ///
    /// # Errors
    ///
    /// Returns [`SeedError::InvalidEncoding`] for malformed input.
    pub fn from_hex(text: &str) -> Result<Self, SeedError> {
        Ok(Self::from_seed(Seed::from_hex(text)?))
    }

    /// Returns the next uniform `u64`.
    pub fn next_u64(&mut self) -> u64 {
        self.inner.next_u64()
    }

    /// Returns the next boolean with equal probability.
    pub fn next_bool(&mut self) -> bool {
        self.inner.gen_bool(0.5)
    }

    /// Returns a uniform element of `GF(2^61 - 1)`.
    ///
    /// `rand::Rng::gen_range` performs rejection sampling and avoids modulo
    /// bias.
    pub fn next_field(&mut self) -> Fp61 {
        Fp61::new(self.inner.gen_range(0..Fp61::MODULUS)).expect("range is canonical")
    }

    /// Returns a uniformly sampled vector.
    #[must_use]
    pub fn field_vector(&mut self, length: usize) -> Vector<Fp61> {
        Vector::new((0..length).map(|_| self.next_field()).collect())
    }

    /// Returns a uniformly sampled matrix.
    #[must_use]
    pub fn field_matrix(&mut self, rows: usize, columns: usize) -> Matrix<Fp61> {
        let values = (0..rows * columns).map(|_| self.next_field()).collect();
        Matrix::from_flat(rows, columns, values).expect("flat data matches dimensions")
    }
}

/// Generates a fresh seed from the operating system CSPRNG.
///
/// The result may seed a reproducible experiment, but deterministic outputs
/// derived from it must still record the seed.
pub fn generate_os_seed() -> Result<Seed, SeedError> {
    let mut bytes = [0_u8; 32];
    OsRng.try_fill_bytes(&mut bytes).map_err(SeedError::Os)?;
    Ok(Seed::from_bytes(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_streams_match() {
        let seed = Seed::from_bytes([7_u8; 32]);
        let mut first = LabRng::from_seed(seed);
        let mut second = LabRng::from_seed(seed);
        assert_eq!(first.next_u64(), second.next_u64());
        assert_eq!(first.next_field(), second.next_field());
    }

    #[test]
    fn seed_hex_round_trips() {
        let seed = Seed::from_bytes([9_u8; 32]);
        assert_eq!(Seed::from_hex(&seed.to_hex()).expect("valid seed"), seed);
        assert!(matches!(
            Seed::from_hex("00"),
            Err(SeedError::InvalidEncoding)
        ));
    }
}
