use proptest::prelude::*;
use vector27_math::{Field, Fp61, Matrix, Modular, Polynomial, QuadraticForm, Vector};

fn field_value() -> impl Strategy<Value = Fp61> {
    (0_u64..Fp61::MODULUS).prop_map(|value| Fp61::new(value).expect("strategy stays canonical"))
}

fn additive_field_triple() -> impl Strategy<Value = (Fp61, Fp61, Fp61)> {
    (field_value(), field_value(), field_value())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(96))]

    #[test]
    fn fp61_addition_and_multiplication_are_associative((a, b, c) in additive_field_triple()) {
        prop_assert_eq!((a + b) + c, a + (b + c));
        prop_assert_eq!((a * b) * c, a * (b * c));
    }

    #[test]
    fn fp61_is_distributive((a, b, c) in additive_field_triple()) {
        prop_assert_eq!(a * (b + c), a * b + a * c);
    }

    #[test]
    fn nonzero_fp61_has_inverse(value in 1_u64..Fp61::MODULUS) {
        let element = Fp61::new(value).expect("canonical");
        let inverse = element.inverse().expect("nonzero element is invertible in a prime field");
        prop_assert_eq!(element * inverse, Fp61::ONE);
    }

    #[test]
    fn modular_arithmetic_matches_wide_reference(
        modulus in 2_u64..20_000,
        left in any::<u64>(),
        right in any::<u64>(),
    ) {
        let arithmetic = Modular::new(modulus).expect("modulus exceeds one");
        let reference_left = u128::from(left % modulus);
        let reference_right = u128::from(right % modulus);
        prop_assert_eq!(
            u128::from(arithmetic.add(left, right)),
            (reference_left + reference_right) % u128::from(modulus)
        );
        prop_assert_eq!(
            u128::from(arithmetic.multiply(left, right)),
            (reference_left * reference_right) % u128::from(modulus)
        );
    }

    #[test]
    fn polynomial_evaluation_is_a_ring_homomorphism(
        left_coefficients in prop::collection::vec(field_value(), 1..8),
        right_coefficients in prop::collection::vec(field_value(), 1..8),
        point in field_value(),
    ) {
        let left = Polynomial::from_coefficients(left_coefficients);
        let right = Polynomial::from_coefficients(right_coefficients);
        prop_assert_eq!(
            (left.clone() + right.clone()).evaluate(point),
            left.evaluate(point) + right.evaluate(point)
        );
        prop_assert_eq!(
            (left.clone() * right.clone()).evaluate(point),
            left.evaluate(point) * right.evaluate(point)
        );
    }

    #[test]
    fn polynomial_division_round_trips(
        numerator in prop::collection::vec(field_value(), 1..9),
        denominator in prop::collection::vec(field_value(), 1..6),
    ) {
        let numerator = Polynomial::from_coefficients(numerator);
        let denominator = Polynomial::from_coefficients(denominator);
        if let Some((quotient, remainder)) = numerator.divmod(&denominator) {
            prop_assert_eq!(quotient * denominator + remainder, numerator);
        }
    }

    #[test]
    fn kernel_basis_annihilates_matrix(
        entries in prop::collection::vec(field_value(), 9),
    ) {
        let matrix = Matrix::from_flat(3, 3, entries).expect("fixed dimensions");
        for vector in matrix.kernel() {
            let product = matrix.multiply_vector(&vector).expect("dimension matches");
            prop_assert!(product.as_slice().iter().all(|value| *value == Fp61::ZERO));
        }
    }

    #[test]
    fn invertible_matrix_inverse_round_trips(entries in prop::collection::vec(field_value(), 9)) {
        let matrix = Matrix::from_flat(3, 3, entries).expect("fixed dimensions");
        if let Some(inverse) = matrix.inverse() {
            let identity = Matrix::identity(3).expect("nonzero dimension");
            prop_assert_eq!(matrix.multiply_matrix(&inverse).expect("square"), identity.clone());
            prop_assert_eq!(inverse.multiply_matrix(&matrix).expect("square"), identity);
        }
    }

    #[test]
    fn quadratic_form_matches_vector_matrix_vector(
        entries in prop::collection::vec(field_value(), 9),
        point in prop::collection::vec(field_value(), 3),
    ) {
        let matrix = Matrix::from_flat(3, 3, entries).expect("fixed dimensions");
        let form = QuadraticForm::new(matrix.clone());
        let vector = Vector::new(point.clone());
        let transformed = matrix.multiply_vector(&vector).expect("dimension matches");
        let mut scalar = Fp61::ZERO;
        for (left, right) in vector.as_slice().iter().zip(transformed.as_slice()) {
            scalar = scalar + *left * *right;
        }
        prop_assert_eq!(form.evaluate(vector.as_slice()).expect("dimension matches"), scalar);
    }
}
