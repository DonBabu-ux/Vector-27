//! Comparison metadata for established post-quantum foundations.
//!
//! **RESEARCH ONLY.** This crate contains descriptions, not implementations.
//! Standardized schemes are comparison baselines and are never described as
//! VECTOR-27 inventions. Sizes are copied from the cited versioned sources;
//! performance is deliberately left unmeasured unless reproduced here.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

use serde::{Deserialize, Serialize};
use vector27_core::ClaimStatus;

/// Cryptographic family of a baseline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BaselineFamily {
    /// Module-lattice key encapsulation.
    ModuleLatticeKem,
    /// Module-lattice signature.
    ModuleLatticeSignature,
    /// Stateless hash-based signature.
    HashBasedSignature,
    /// Code-based key encapsulation.
    CodeBasedKem,
    /// Code-based signature.
    CodeBasedSignature,
    /// Multivariate quadratic signature.
    MultivariateSignature,
    /// State-based hash signature family.
    StatefulHashSignature,
}

/// Standardization or research status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BaselineStatus {
    /// Final NIST FIPS standard.
    Standardized,
    /// Selected or published research construction with no NIST standard here.
    ResearchConstruction,
    /// Included for historical comparison.
    Historical,
}

/// A versioned citation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Citation {
    /// Citation label.
    pub label: String,
    /// Stable DOI or standard identifier.
    pub identifier: String,
    /// Canonical URL.
    pub url: String,
}

/// Exact object sizes in bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ObjectSizes {
    /// Public or encapsulation key size.
    pub public_key: Option<usize>,
    /// Secret or decapsulation key size.
    pub secret_key: Option<usize>,
    /// Ciphertext size for KEMs.
    pub ciphertext: Option<usize>,
    /// Signature size for signatures.
    pub signature: Option<usize>,
    /// Shared-secret size for KEMs.
    pub shared_secret: Option<usize>,
}

/// One baseline comparison record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BaselineRecord {
    /// Stable baseline identifier.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Family.
    pub family: BaselineFamily,
    /// Standardization status.
    pub status: BaselineStatus,
    /// Mathematical foundation.
    pub mathematical_foundation: String,
    /// Security assumption and its evidence classification.
    pub security_assumption: String,
    /// Assumption classification.
    pub assumption_status: ClaimStatus,
    /// Known attack summary; not exhaustive.
    pub known_attacks: Vec<String>,
    /// Security model summary.
    pub security_model: String,
    /// NIST security category, when applicable.
    pub nist_security_category: Option<u32>,
    /// Nominal security strength in bits, when applicable.
    pub nominal_security_strength_bits: Option<u32>,
    /// Exact source-backed object sizes.
    pub sizes: ObjectSizes,
    /// Performance statement. `NOT MEASURED IN THIS WORKSPACE` is used when absent.
    pub performance: String,
    /// Implementation risks.
    pub implementation_risks: Vec<String>,
    /// Quantum attack considerations.
    pub quantum_considerations: String,
    /// Versioned sources.
    pub citations: Vec<Citation>,
}

/// Returns the complete versioned baseline registry.
#[must_use]
pub fn baseline_registry() -> Vec<BaselineRecord> {
    let mut records = Vec::new();
    records.extend(ml_kem_records());
    records.extend(ml_dsa_records());
    records.extend(slh_dsa_records());
    records.extend(other_foundation_records());
    records
}

const fn category_strength(category: u32) -> u32 {
    match category {
        1 | 2 => 128,
        3 => 192,
        5 => 256,
        _ => 0,
    }
}

fn ml_kem_records() -> Vec<BaselineRecord> {
    let citation = Citation {
        label: "NIST FIPS 203 (final, 2024)".to_owned(),
        identifier: "doi:10.6028/NIST.FIPS.203".to_owned(),
        url: "https://csrc.nist.gov/pubs/fips/203/final".to_owned(),
    };
    [
        (512_u32, 1_u32, 800_usize, 1632, 768, "ML-KEM-512"),
        (768, 3, 1184, 2400, 1088, "ML-KEM-768"),
        (1024, 5, 1568, 3168, 1568, "ML-KEM-1024"),
    ]
    .into_iter()
    .map(
        |(_bits, category, public_key, secret_key, ciphertext, name)| BaselineRecord {
            id: format!("NIST-FIPS-203-{name}"),
            name: name.to_owned(),
            family: BaselineFamily::ModuleLatticeKem,
            status: BaselineStatus::Standardized,
            mathematical_foundation: "Module-LWE and module lattices over the ring Z_q[X]/(X^256 + 1).".to_owned(),
            security_assumption: "The hardness of module-LWE and related module-lattice problems; this is an established research conjecture, not a theorem.".to_owned(),
            assumption_status: ClaimStatus::Established,
            known_attacks: vec![
                "Algebraic attacks against special structured instances.".to_owned(),
                "Decoding attacks analyzed by the NIST process and subsequent literature.".to_owned(),
                "Implementation attacks such as fault and side-channel attacks; not a proof of the mathematical assumption.".to_owned(),
            ],
            security_model: "IND-CCA2 KEM as specified by FIPS 203, including implicit rejection on decapsulation failure.".to_owned(),
            nist_security_category: Some(category),
            nominal_security_strength_bits: Some(category_strength(category)),
            sizes: ObjectSizes {
                public_key: Some(public_key),
                secret_key: Some(secret_key),
                ciphertext: Some(ciphertext),
                signature: None,
                shared_secret: Some(32),
            },
            performance: "NOT MEASURED IN THIS WORKSPACE. Consult FIPS 203 and reproducible platform-specific benchmarks.".to_owned(),
            implementation_risks: vec![
                "NTT and secret-dependent coefficient arithmetic.".to_owned(),
                "Decapsulation failure handling and implicit rejection.".to_owned(),
                "Key serialization and encapsulation-key validation.".to_owned(),
            ],
            quantum_considerations: "FIPS 203 states a belief in security against quantum computers; this workspace does not independently prove that claim. Quantum lattice decoding analyses must be tracked.".to_owned(),
            citations: vec![citation.clone()],
        },
    )
    .collect()
}

fn ml_dsa_records() -> Vec<BaselineRecord> {
    let citation = Citation {
        label: "NIST FIPS 204 (final, 2024)".to_owned(),
        identifier: "doi:10.6028/NIST.FIPS.204".to_owned(),
        url: "https://csrc.nist.gov/pubs/fips/204/final".to_owned(),
    };
    [
        (44_u32, 2_u32, 1312_usize, 2560, 2420, "ML-DSA-44"),
        (65, 3, 1952, 4032, 3309, "ML-DSA-65"),
        (87, 5, 2592, 4896, 4627, "ML-DSA-87"),
    ]
    .into_iter()
    .map(
        |(_level, category, public_key, secret_key, signature, name)| BaselineRecord {
            id: format!("NIST-FIPS-204-{name}"),
            name: name.to_owned(),
            family: BaselineFamily::ModuleLatticeSignature,
            status: BaselineStatus::Standardized,
            mathematical_foundation: "Module lattices and module-LWE/SIS-style assumptions, with Fiat-Shamir with aborts.".to_owned(),
            security_assumption: "Module-lattice computational problems; the reduction and concrete security claim are those established by the standard and primary literature.".to_owned(),
            assumption_status: ClaimStatus::Established,
            known_attacks: vec![
                "Lattice attacks on the underlying computational problems.".to_owned(),
                "Side-channel, fault, and decoding attacks against implementations.".to_owned(),
            ],
            security_model: "Unforgeability under the FIPS 204 target and specified message/pre-hash domains.".to_owned(),
            nist_security_category: Some(category),
            nominal_security_strength_bits: Some(category_strength(category)),
            sizes: ObjectSizes {
                public_key: Some(public_key),
                secret_key: Some(secret_key),
                ciphertext: None,
                signature: Some(signature),
                shared_secret: None,
            },
            performance: "NOT MEASURED IN THIS WORKSPACE. Consult FIPS 204 and reproducible platform-specific benchmarks.".to_owned(),
            implementation_risks: vec![
                "Secret-dependent rejection sampling and hint decoding.".to_owned(),
                "Nonce and randomness handling.".to_owned(),
                "Canonical encoding and signature verification.".to_owned(),
            ],
            quantum_considerations: "FIPS 204 states a belief in security against quantum computers; this is not independently proved here. Quantum decoding attacks remain an active research topic.".to_owned(),
            citations: vec![citation.clone()],
        },
    )
    .collect()
}

fn slh_dsa_records() -> Vec<BaselineRecord> {
    let citation = Citation {
        label: "NIST FIPS 205 (final, 2024)".to_owned(),
        identifier: "doi:10.6028/NIST.FIPS.205".to_owned(),
        url: "https://csrc.nist.gov/pubs/fips/205/final".to_owned(),
    };
    let families = ["SHA2", "SHAKE"];
    let levels = [
        (128_u32, 1_u32, 32_usize, 64, 7856, "s"),
        (128, 1, 32, 64, 17088, "f"),
        (192, 3, 48, 96, 16224, "s"),
        (192, 3, 48, 96, 35664, "f"),
        (256, 5, 64, 128, 29792, "s"),
        (256, 5, 64, 128, 49856, "f"),
    ];
    let mut records = Vec::new();
    for family in families {
        for (bits, category, public_key, secret_key, signature, speed) in levels {
            let name = format!("SLH-DSA-{family}-{bits}{speed}");
            records.push(BaselineRecord {
                id: format!("NIST-FIPS-205-{name}"),
                name,
                family: BaselineFamily::HashBasedSignature,
                status: BaselineStatus::Standardized,
                mathematical_foundation: "Stateless hash-based signatures based on hypertree and WOTS/FORS structures.".to_owned(),
                security_assumption: "Preimage, second-preimage, and related properties of the specified hash functions, together with hypertree security analysis.".to_owned(),
                assumption_status: ClaimStatus::Established,
                known_attacks: vec![
                    "Generic preimage attacks against the underlying hash functions.".to_owned(),
                    "Implementation and state-management attacks where applicable.".to_owned(),
                ],
                security_model: "Stateless digital signatures with the FIPS 205 message model and stated hash-function assumptions.".to_owned(),
                nist_security_category: Some(category),
                nominal_security_strength_bits: Some(category_strength(category)),
                sizes: ObjectSizes {
                    public_key: Some(public_key),
                    secret_key: Some(secret_key),
                    ciphertext: None,
                    signature: Some(signature),
                    shared_secret: None,
                },
                performance: "NOT MEASURED IN THIS WORKSPACE. Signing/verification trade-offs vary substantially by the s/f variants.".to_owned(),
                implementation_risks: vec![
                    "Hash-function implementation and address management.".to_owned(),
                    "Large signature encoding and memory use.".to_owned(),
                    "Randomized signing behavior and secret-seed handling.".to_owned(),
                ],
                quantum_considerations: "FIPS 205 ties security to hash-function properties; a generic quantum preimage attack has a square-root query advantage under standard idealized assumptions. No VECTOR-27 comparison claim is inferred.".to_owned(),
                citations: vec![citation.clone()],
            });
        }
    }
    records
}

fn other_foundation_records() -> Vec<BaselineRecord> {
    vec![
        BaselineRecord {
            id: "ALT-CODEC-MCE".to_owned(),
            name: "Classic McEliece".to_owned(),
            family: BaselineFamily::CodeBasedKem,
            status: BaselineStatus::ResearchConstruction,
            mathematical_foundation: "Binary Goppa-code syndrome decoding with a systematic generator matrix and Niederreiter-style transformations.".to_owned(),
            security_assumption: "Decoding random-looking structured code instances; IND-CPA security is tied to code-decoding hardness.".to_owned(),
            assumption_status: ClaimStatus::Established,
            known_attacks: vec![
                "Information-set decoding and its improvements.".to_owned(),
                "Structural attacks against unsuitable parameter choices and implementations.".to_owned(),
            ],
            security_model: "IND-CPA KEM in the selected submission specification; exact version and parameter set must be cited for comparisons.".to_owned(),
            nist_security_category: None,
            nominal_security_strength_bits: None,
            sizes: ObjectSizes {
                public_key: None,
                secret_key: None,
                ciphertext: None,
                signature: None,
                shared_secret: Some(32),
            },
            performance: "NOT MEASURED IN THIS WORKSPACE. Large public keys and conservative parameters dominate practical comparisons.".to_owned(),
            implementation_risks: vec!["Large matrix/key objects.".to_owned(), "Constant-time implementation and side-channel leakage.".to_owned()],
            quantum_considerations: "Generic and structured quantum decoding attacks must be considered; no independent quantum-resistance conclusion is made here.".to_owned(),
            citations: vec![Citation {
                label: "Classic McEliece specification".to_owned(),
                identifier: "Versioned specification at classic.mceliece.org".to_owned(),
                url: "https://classic.mceliece.org/".to_owned(),
            }],
        },
        BaselineRecord {
            id: "ALT-CODEC-HQC".to_owned(),
            name: "HQC".to_owned(),
            family: BaselineFamily::CodeBasedKem,
            status: BaselineStatus::ResearchConstruction,
            mathematical_foundation: "Quasi-cyclic code decoding with Reed-Muller and Reed-Solomon concatenated structure.".to_owned(),
            security_assumption: "Hardness of decoding the selected structured code family.".to_owned(),
            assumption_status: ClaimStatus::Established,
            known_attacks: vec!["Decoding attacks and parameter trade-offs reported in the literature.".to_owned()],
            security_model: "IND-CPA KEM in the selected submission version; exact version and parameters must be cited for comparisons.".to_owned(),
            nist_security_category: None,
            nominal_security_strength_bits: None,
            sizes: ObjectSizes {
                public_key: None,
                secret_key: None,
                ciphertext: None,
                signature: None,
                shared_secret: None,
            },
            performance: "NOT MEASURED IN THIS WORKSPACE. Consult the exact versioned specification and reproducible benchmarks.".to_owned(),
            implementation_risks: vec!["Version-sensitive parameter encodings.".to_owned(), "Constant-time polynomial and vector operations.".to_owned()],
            quantum_considerations: "Quantum decoding attacks require version-specific analysis; no claim is made here.".to_owned(),
            citations: vec![Citation {
                label: "HQC specification".to_owned(),
                identifier: "Versioned specification at hqc.laas.fr".to_owned(),
                url: "https://hqc.laas.fr/".to_owned(),
            }],
        },
        BaselineRecord {
            id: "ALT-MQ-UOV".to_owned(),
            name: "Unbalanced Oil and Vinegar".to_owned(),
            family: BaselineFamily::MultivariateSignature,
            status: BaselineStatus::ResearchConstruction,
            mathematical_foundation: "Multivariate quadratic signatures with an oil-vinegar public/private structure and a central-map trapdoor.".to_owned(),
            security_assumption: "Multivariate quadratic solving and the secrecy of a structured central map; security reductions are not fully general.".to_owned(),
            assumption_status: ClaimStatus::Established,
            known_attacks: vec![
                "Direct algebraic and Gröbner-basis attacks.".to_owned(),
                "Linearization and attacks exploiting unbalanced oil-vinegar structure.".to_owned(),
                "Implementation and key-generation attacks.".to_owned(),
            ],
            security_model: "Depends on the selected UOV variant and its published specification; it is not a NIST FIPS standard here.".to_owned(),
            nist_security_category: None,
            nominal_security_strength_bits: None,
            sizes: ObjectSizes {
                public_key: None,
                secret_key: None,
                ciphertext: None,
                signature: None,
                shared_secret: None,
            },
            performance: "NOT MEASURED IN THIS WORKSPACE. Consult the selected versioned implementation and benchmark methodology.".to_owned(),
            implementation_risks: vec!["Complex key generation and field arithmetic.".to_owned(), "Secret central-map handling and side channels.".to_owned()],
            quantum_considerations: "Quantum polynomial-system attacks and Grover-style search affect the relevant assumptions; no VECTOR-27 quantum claim is inferred.".to_owned(),
            citations: vec![Citation {
                label: "UOV reference implementation and specification".to_owned(),
                identifier: "UOV reference implementation".to_owned(),
                url: "https://www.uovsig.org/".to_owned(),
            }],
        },
        BaselineRecord {
            id: "ALT-HASH-LMS-XMSS".to_owned(),
            name: "LMS and XMSS".to_owned(),
            family: BaselineFamily::StatefulHashSignature,
            status: BaselineStatus::Standardized,
            mathematical_foundation: "Merkle-tree hash-based one-time signatures with either stateful update rules or Merkle signatures.".to_owned(),
            security_assumption: "Hash-function security and one-time-signature/hash-tree assumptions.".to_owned(),
            assumption_status: ClaimStatus::Established,
            known_attacks: vec!["Generic preimage attacks against hash functions.".to_owned(), "State-management and implementation failures for stateful use.".to_owned()],
            security_model: "State management differs between LMS and XMSS; NIST SP 800-208 specifies supported uses.".to_owned(),
            nist_security_category: None,
            nominal_security_strength_bits: None,
            sizes: ObjectSizes {
                public_key: None,
                secret_key: None,
                ciphertext: None,
                signature: None,
                shared_secret: None,
            },
            performance: "NOT MEASURED IN THIS WORKSPACE. Consult NIST SP 800-208 and versioned implementation benchmarks.".to_owned(),
            implementation_risks: vec!["State correctness and rollback resistance.".to_owned(), "Hash-function implementation and key management.".to_owned()],
            quantum_considerations: "The assumptions are tied to hash-function preimage resistance; generic quantum preimage search gives a square-root advantage under standard idealized assumptions.".to_owned(),
            citations: vec![Citation {
                label: "NIST SP 800-208".to_owned(),
                identifier: "doi:10.6028/NIST.SP.800-208".to_owned(),
                url: "https://csrc.nist.gov/pubs/sp/800/208/final".to_owned(),
            }],
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_has_unique_identifiers() {
        let registry = baseline_registry();
        let mut identifiers: Vec<_> = registry.iter().map(|record| record.id.as_str()).collect();
        identifiers.sort_unstable();
        let count = identifiers.len();
        identifiers.dedup();
        assert_eq!(identifiers.len(), count);
    }

    #[test]
    fn standardized_sizes_are_populated() {
        for record in baseline_registry() {
            if record.status == BaselineStatus::Standardized
                && record.family != BaselineFamily::StatefulHashSignature
            {
                assert!(record.sizes.public_key.is_some());
                assert!(record.sizes.secret_key.is_some());
            }
        }
    }
}
