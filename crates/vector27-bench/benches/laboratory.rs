use criterion::{Criterion, criterion_group, criterion_main};
use vector27_math::{Fp61, Matrix, Polynomial};

fn field(value: u64) -> Fp61 {
    Fp61::new(value).expect("canonical benchmark input")
}

fn benchmark_math_laboratory(criterion: &mut Criterion) {
    let left = field(1_000_003);
    let right = field(999_983);
    criterion.bench_function("fp61_multiply", |bencher| bencher.iter(|| left * right));

    let polynomial_left = Polynomial::from_coefficients((0..32).map(field).collect());
    let polynomial_right = Polynomial::from_coefficients((0..32).map(field).collect());
    criterion.bench_function("polynomial_multiply_degree_31", |bencher| {
        bencher.iter(|| polynomial_left.clone() * polynomial_right.clone())
    });

    let matrix = Matrix::from_rows(
        (0..24)
            .map(|row| {
                (0..24)
                    .map(|column| field((row * 24 + column + 1) as u64))
                    .collect()
            })
            .collect(),
    )
    .expect("rectangular benchmark matrix");
    criterion.bench_function("matrix_rank_24x24", |bencher| {
        bencher.iter(|| matrix.rank())
    });
}

criterion_group!(benches, benchmark_math_laboratory);
criterion_main!(benches);
