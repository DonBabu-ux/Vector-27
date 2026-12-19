//! Dense matrices, vectors, row reduction, rank, and kernel calculations.
//!
//! Matrices use row-major storage. Matrix multiplication takes `O(mnk)`
//! time for dimensions `m x k` and `k x n`. Row-reduced echelon form, rank,
//! and a nullspace basis take `O(rows * columns * min(rows, columns))` time
//! and `O(rows * columns)` additional space.

use crate::field::Field;
use core::ops::{Add, Mul, Neg, Sub};
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Matrix or vector construction error.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum LinearAlgebraError {
    /// Rows did not contain the same number of elements.
    #[error("matrix rows must have equal length")]
    RaggedRows,
    /// Flat data length did not match the declared dimensions.
    #[error("matrix data length does not match dimensions")]
    DataLengthMismatch,
    /// Matrix dimensions were incompatible with an operation.
    #[error("incompatible matrix dimensions: {0}")]
    DimensionMismatch(&'static str),
    /// A zero-sized dimension was supplied where a non-empty domain is required.
    #[error("dimension must be greater than zero: {0}")]
    EmptyDimension(&'static str),
}

/// A finite-field vector.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(bound(
    serialize = "F: serde::Serialize",
    deserialize = "F: serde::Deserialize<'de>"
))]
pub struct Vector<F> {
    values: Vec<F>,
}

impl<F> Vector<F> {
    /// Constructs a vector.
    #[must_use]
    pub fn new(values: Vec<F>) -> Self {
        Self { values }
    }

    /// Returns vector entries.
    #[must_use]
    pub fn as_slice(&self) -> &[F] {
        &self.values
    }

    /// Returns vector length.
    #[must_use]
    pub fn len(&self) -> usize {
        self.values.len()
    }

    /// Returns whether the vector has no entries.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// Returns an entry.
    #[must_use]
    pub fn get(&self, index: usize) -> Option<&F> {
        self.values.get(index)
    }

    /// Consumes the vector into its entries.
    #[must_use]
    pub fn into_vec(self) -> Vec<F> {
        self.values
    }
}

impl<F> Add for Vector<F>
where
    F: Field,
{
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        assert_eq!(self.len(), rhs.len(), "vector lengths must match");
        Self::new(
            self.values
                .into_iter()
                .zip(rhs.values)
                .map(|(left, right)| left + right)
                .collect(),
        )
    }
}

impl<F> Sub for Vector<F>
where
    F: Field,
{
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        assert_eq!(self.len(), rhs.len(), "vector lengths must match");
        Self::new(
            self.values
                .into_iter()
                .zip(rhs.values)
                .map(|(left, right)| left - right)
                .collect(),
        )
    }
}

impl<F> Neg for Vector<F>
where
    F: Field,
{
    type Output = Self;

    fn neg(self) -> Self::Output {
        Self::new(
            self.values
                .into_iter()
                .map(|value| value.negate())
                .collect(),
        )
    }
}

impl<F> Mul<F> for Vector<F>
where
    F: Field,
{
    type Output = Self;

    fn mul(self, rhs: F) -> Self::Output {
        Self::new(self.values.into_iter().map(|value| value * rhs).collect())
    }
}

/// A dense finite-field matrix.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(bound(
    serialize = "F: serde::Serialize",
    deserialize = "F: serde::Deserialize<'de>"
))]
pub struct Matrix<F> {
    rows: usize,
    columns: usize,
    data: Vec<F>,
}

impl<F> Matrix<F>
where
    F: Clone,
{
    /// Constructs a matrix from equally sized rows.
    ///
    /// # Errors
    ///
    /// Returns [`LinearAlgebraError::RaggedRows`] if row lengths differ.
    pub fn from_rows(rows: Vec<Vec<F>>) -> Result<Self, LinearAlgebraError> {
        let row_count = rows.len();
        let column_count = rows.first().map_or(0, Vec::len);
        if rows.iter().any(|row| row.len() != column_count) {
            return Err(LinearAlgebraError::RaggedRows);
        }
        Ok(Self {
            rows: row_count,
            columns: column_count,
            data: rows.into_iter().flatten().collect(),
        })
    }

    /// Constructs a matrix from flat row-major data.
    ///
    /// # Errors
    ///
    /// Returns [`LinearAlgebraError::DataLengthMismatch`] if the data length
    /// does not equal `rows * columns`.
    pub fn from_flat(
        rows: usize,
        columns: usize,
        data: Vec<F>,
    ) -> Result<Self, LinearAlgebraError> {
        if data.len() != rows.saturating_mul(columns) {
            return Err(LinearAlgebraError::DataLengthMismatch);
        }
        Ok(Self {
            rows,
            columns,
            data,
        })
    }

    /// Returns the number of rows.
    #[must_use]
    pub const fn rows(&self) -> usize {
        self.rows
    }

    /// Returns the number of columns.
    #[must_use]
    pub const fn columns(&self) -> usize {
        self.columns
    }

    /// Returns whether the matrix contains no entries.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.rows == 0 || self.columns == 0
    }

    /// Returns flat row-major data.
    #[must_use]
    pub fn as_slice(&self) -> &[F] {
        &self.data
    }

    /// Returns a row slice.
    #[must_use]
    pub fn row(&self, index: usize) -> Option<&[F]> {
        if index >= self.rows {
            return None;
        }
        let start = index * self.columns;
        Some(&self.data[start..start + self.columns])
    }

    /// Returns an entry by row and column.
    #[must_use]
    pub fn get(&self, row: usize, column: usize) -> Option<&F> {
        if row >= self.rows || column >= self.columns {
            None
        } else {
            self.data.get(row * self.columns + column)
        }
    }

    /// Sets an entry by row and column.
    ///
    /// # Errors
    ///
    /// Returns `false` when the coordinates are outside the matrix.
    pub fn set(&mut self, row: usize, column: usize, value: F) -> bool {
        if row >= self.rows || column >= self.columns {
            return false;
        }
        self.data[row * self.columns + column] = value;
        true
    }

    /// Returns matrix rows.
    ///
    /// # Errors
    ///
    /// Returns [`LinearAlgebraError::RaggedRows`] if rows are ragged.
    pub fn to_rows(&self) -> Result<Vec<Vec<F>>, LinearAlgebraError> {
        let mut rows = Vec::with_capacity(self.rows);
        for index in 0..self.rows {
            let start = index * self.columns;
            rows.push(self.data[start..start + self.columns].to_vec());
        }
        Ok(rows)
    }
}

impl<F> Matrix<F>
where
    F: Field,
{
    /// Constructs a zero matrix.
    #[must_use]
    pub fn zeros(rows: usize, columns: usize) -> Self {
        Self {
            rows,
            columns,
            data: vec![F::ZERO; rows.saturating_mul(columns)],
        }
    }

    /// Constructs an identity matrix.
    ///
    /// # Errors
    ///
    /// Returns [`LinearAlgebraError::EmptyDimension`] when the dimension is
    /// zero.
    pub fn identity(dimension: usize) -> Result<Self, LinearAlgebraError> {
        if dimension == 0 {
            return Err(LinearAlgebraError::EmptyDimension("identity dimension"));
        }
        let mut matrix = Self::zeros(dimension, dimension);
        for index in 0..dimension {
            matrix.data[index * dimension + index] = F::ONE;
        }
        Ok(matrix)
    }

    /// Multiplies this matrix by a column vector.
    ///
    /// # Errors
    ///
    /// Returns [`LinearAlgebraError::DimensionMismatch`] if vector length does
    /// not equal the number of columns.
    pub fn multiply_vector(&self, vector: &Vector<F>) -> Result<Vector<F>, LinearAlgebraError> {
        if vector.len() != self.columns {
            return Err(LinearAlgebraError::DimensionMismatch(
                "matrix columns and vector length differ",
            ));
        }
        let mut result = vec![F::ZERO; self.rows];
        for row in 0..self.rows {
            let mut sum = F::ZERO;
            for column in 0..self.columns {
                sum = sum + self.data[row * self.columns + column] * vector.as_slice()[column];
            }
            result[row] = sum;
        }
        Ok(Vector::new(result))
    }

    /// Multiplies this matrix by another matrix.
    ///
    /// # Errors
    ///
    /// Returns [`LinearAlgebraError::DimensionMismatch`] if inner dimensions
    /// differ.
    pub fn multiply_matrix(&self, rhs: &Self) -> Result<Self, LinearAlgebraError> {
        if self.columns != rhs.rows {
            return Err(LinearAlgebraError::DimensionMismatch(
                "inner matrix dimensions differ",
            ));
        }
        let mut result = Self::zeros(self.rows, rhs.columns);
        for row in 0..self.rows {
            for inner in 0..self.columns {
                let left = self.data[row * self.columns + inner];
                if left == F::ZERO {
                    continue;
                }
                for column in 0..rhs.columns {
                    let index = row * rhs.columns + column;
                    result.data[index] =
                        result.data[index] + left * rhs.data[inner * rhs.columns + column];
                }
            }
        }
        Ok(result)
    }

    /// Computes the transpose in `O(rows * columns)` time.
    #[must_use]
    pub fn transpose(&self) -> Self {
        let mut result = Self::zeros(self.columns, self.rows);
        for row in 0..self.rows {
            for column in 0..self.columns {
                result.data[column * self.rows + row] = self.data[row * self.columns + column];
            }
        }
        result
    }

    /// Computes reduced row-echelon form, pivot columns, and rank.
    #[must_use]
    pub fn row_reduce(&self) -> RowReduction<F> {
        let mut reduced = self.clone();
        let mut pivot_columns = Vec::new();
        let mut pivot_row = 0;

        for column in 0..self.columns {
            if pivot_row >= self.rows {
                break;
            }
            let candidate = (pivot_row..self.rows)
                .find(|row| reduced.data[row * self.columns + column] != F::ZERO);
            let Some(candidate) = candidate else {
                continue;
            };

            if candidate != pivot_row {
                for index in 0..self.columns {
                    reduced.data.swap(
                        pivot_row * self.columns + index,
                        candidate * self.columns + index,
                    );
                }
            }

            let pivot = reduced.data[pivot_row * self.columns + column];
            let pivot_inverse = pivot.inverse().expect("nonzero pivot has inverse");
            for index in 0..self.columns {
                reduced.data[pivot_row * self.columns + index] =
                    reduced.data[pivot_row * self.columns + index] * pivot_inverse;
            }

            for row in 0..self.rows {
                if row == pivot_row {
                    continue;
                }
                let factor = reduced.data[row * self.columns + column];
                if factor == F::ZERO {
                    continue;
                }
                for index in 0..self.columns {
                    let target = row * self.columns + index;
                    reduced.data[target] = reduced.data[target]
                        - factor * reduced.data[pivot_row * self.columns + index];
                }
            }

            pivot_columns.push(column);
            pivot_row += 1;
        }

        RowReduction {
            matrix: reduced,
            pivot_columns,
            rank: pivot_row,
        }
    }

    /// Returns the matrix rank.
    #[must_use]
    pub fn rank(&self) -> usize {
        self.row_reduce().rank
    }

    /// Solves `A x = b` and returns one particular solution.
    ///
    /// The method supports square and underdetermined systems. Free variables
    /// are set to zero. For a square system this is the unique solution when
    /// it exists.
    ///
    /// # Errors
    ///
    /// Returns `None` when the system is inconsistent. A non-square matrix is
    /// interpreted as an underdetermined system when consistent.
    #[must_use]
    pub fn solve_vector(&self, right_hand_side: &Vector<F>) -> Option<Vector<F>> {
        if right_hand_side.len() != self.rows {
            return None;
        }
        if self.rows == 0 || self.columns == 0 {
            return None;
        }
        let mut augmented_rows = self.to_rows().expect("matrix rows are rectangular");
        for (row, value) in augmented_rows.iter_mut().zip(right_hand_side.as_slice()) {
            row.push(*value);
        }
        let augmented = Matrix::from_rows(augmented_rows).expect("augmented rows are rectangular");
        let reduction = augmented.row_reduce();

        // An inconsistent row is `[0 ... 0 | nonzero]`. Detect it explicitly
        // so a pivot in the augmented column is never interpreted as a
        // coefficient pivot.
        for row in 0..self.rows {
            let coefficients_are_zero = (0..self.columns)
                .all(|column| reduction.matrix.get(row, column).copied() == Some(F::ZERO));
            let rhs = reduction
                .matrix
                .get(row, self.columns)
                .copied()
                .unwrap_or(F::ZERO);
            if coefficients_are_zero && rhs != F::ZERO {
                return None;
            }
        }

        let mut solution = vec![F::ZERO; self.columns];
        for (pivot_row, pivot_column) in reduction.pivot_columns.iter().enumerate() {
            if *pivot_column >= self.columns {
                return None;
            }
            solution[*pivot_column] = reduction
                .matrix
                .get(pivot_row, self.columns)
                .copied()
                .unwrap_or(F::ZERO);
        }
        Some(Vector::new(solution))
    }

    /// Returns the inverse of a square matrix.
    ///
    /// # Errors
    ///
    /// Returns `None` when the matrix is not square or is singular.
    #[must_use]
    pub fn inverse(&self) -> Option<Self> {
        if self.rows != self.columns {
            return None;
        }
        let mut inverse_data = vec![F::ZERO; self.rows * self.columns];
        for column in 0..self.columns {
            let mut unit = vec![F::ZERO; self.columns];
            unit[column] = F::ONE;
            let solved = self.solve_vector(&Vector::new(unit))?;
            for (row, value) in solved.as_slice().iter().enumerate() {
                inverse_data[row * self.columns + column] = *value;
            }
        }
        Matrix::from_flat(self.rows, self.columns, inverse_data).ok()
    }

    /// Returns a basis of the right nullspace (kernel).
    ///
    /// The returned vectors are indexed by free columns and use reduced
    /// row-echelon form values. For a matrix with `r` rows and `c` columns,
    /// computation takes `O(r * c * min(r, c))` time and `O(r * c + c^2)`
    /// space.
    #[must_use]
    pub fn kernel(&self) -> Vec<Vector<F>> {
        let reduction = self.row_reduce();
        let pivot_set: Vec<bool> = (0..self.columns)
            .map(|column| reduction.pivot_columns.contains(&column))
            .collect();
        let mut basis = Vec::new();

        for free_column in 0..self.columns {
            if pivot_set[free_column] {
                continue;
            }
            let mut vector = vec![F::ZERO; self.columns];
            vector[free_column] = F::ONE;
            for (pivot_index, pivot_column) in reduction.pivot_columns.iter().enumerate() {
                vector[*pivot_column] =
                    reduction.matrix.data[pivot_index * self.columns + free_column].negate();
            }
            basis.push(Vector::new(vector));
        }
        basis
    }

    /// Returns the column space basis in reduced-row-echelon pivot order.
    #[must_use]
    pub fn column_space(&self) -> Vec<Vector<F>> {
        let pivot_columns = self.row_reduce().pivot_columns;
        pivot_columns
            .into_iter()
            .map(|column| {
                Vector::new(
                    (0..self.rows)
                        .map(|row| self.data[row * self.columns + column])
                        .collect(),
                )
            })
            .collect()
    }
}

impl<F> Add for Matrix<F>
where
    F: Field,
{
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        assert_eq!(self.shape(), rhs.shape(), "matrix shapes must match");
        let mut result = self;
        for (left, right) in result.data.iter_mut().zip(rhs.data) {
            *left = *left + right;
        }
        result
    }
}

impl<F> Sub for Matrix<F>
where
    F: Field,
{
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        assert_eq!(self.shape(), rhs.shape(), "matrix shapes must match");
        let mut result = self;
        for (left, right) in result.data.iter_mut().zip(rhs.data) {
            *left = *left - right;
        }
        result
    }
}

impl<F> Matrix<F> {
    fn shape(&self) -> (usize, usize) {
        (self.rows, self.columns)
    }
}

/// Result of row reduction.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(bound(
    serialize = "F: serde::Serialize",
    deserialize = "F: serde::Deserialize<'de>"
))]
pub struct RowReduction<F> {
    /// Matrix in reduced row-echelon form.
    pub matrix: Matrix<F>,
    /// Pivot columns in increasing order.
    pub pivot_columns: Vec<usize>,
    /// Matrix rank.
    pub rank: usize,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field::Fp61;

    fn field(value: u64) -> Fp61 {
        Fp61::new(value).expect("canonical")
    }

    #[test]
    fn computes_rank_and_kernel() {
        let matrix = Matrix::from_rows(vec![
            vec![field(1), field(2), field(3)],
            vec![field(2), field(4), field(6)],
        ])
        .expect("rectangular matrix");
        assert_eq!(matrix.rank(), 1);
        let kernel = matrix.kernel();
        assert_eq!(kernel.len(), 2);
        for vector in &kernel {
            let product = matrix
                .multiply_vector(vector)
                .expect("compatible dimensions");
            assert!(product.as_slice().iter().all(|value| *value == field(0)));
        }
    }

    #[test]
    fn inverse_round_trips() {
        let matrix = Matrix::from_rows(vec![vec![field(4), field(7)], vec![field(2), field(6)]])
            .expect("square matrix");
        let inverse = matrix.inverse().expect("invertible matrix");
        assert_eq!(
            matrix.multiply_matrix(&inverse).expect("square dimensions"),
            Matrix::identity(2).expect("nonzero dimension")
        );
    }

    #[test]
    fn multiplies_matrices() {
        let left = Matrix::from_rows(vec![vec![field(1), field(2)], vec![field(3), field(4)]])
            .expect("matrix");
        let right = Matrix::from_rows(vec![vec![field(5), field(6)], vec![field(7), field(8)]])
            .expect("matrix");
        let product = left.multiply_matrix(&right).expect("compatible dimensions");
        assert_eq!(product.row(0), Some([field(19), field(22)].as_slice()));
        assert_eq!(product.row(1), Some([field(43), field(50)].as_slice()));
    }

    #[test]
    fn solves_square_and_underdetermined_systems() {
        let square = Matrix::from_rows(vec![vec![field(2), field(1)], vec![field(1), field(1)]])
            .expect("matrix");
        let solution = square
            .solve_vector(&Vector::new(vec![field(5), field(3)]))
            .expect("consistent square system");
        assert_eq!(solution.as_slice(), &[field(2), field(1)]);
        assert_eq!(
            square
                .multiply_vector(&solution)
                .expect("compatible dimensions")
                .as_slice(),
            &[field(5), field(3)]
        );

        let underdetermined =
            Matrix::from_rows(vec![vec![field(1), field(1), field(0)]]).expect("matrix");
        let solution = underdetermined
            .solve_vector(&Vector::new(vec![field(2)]))
            .expect("consistent underdetermined system");
        assert_eq!(solution.as_slice(), &[field(2), field(0), field(0)]);
    }

    #[test]
    fn rejects_inconsistent_systems_without_panicking() {
        let matrix = Matrix::from_rows(vec![vec![field(1), field(1)], vec![field(1), field(1)]])
            .expect("matrix");
        assert!(
            matrix
                .solve_vector(&Vector::new(vec![field(1), field(2)]))
                .is_none()
        );
        let singular = Matrix::from_rows(vec![vec![field(1), field(1)], vec![field(2), field(2)]])
            .expect("matrix");
        assert!(
            singular
                .solve_vector(&Vector::new(vec![field(1), field(2)]))
                .is_some()
        );
    }

    #[test]
    fn rejects_ragged_and_mismatched_construction() {
        assert_eq!(
            Matrix::<Fp61>::from_rows(vec![vec![field(1)], vec![field(1), field(2)]]),
            Err(LinearAlgebraError::RaggedRows)
        );
        assert_eq!(
            Matrix::from_flat(2, 2, vec![field(1), field(2), field(3)]),
            Err(LinearAlgebraError::DataLengthMismatch)
        );
        assert_eq!(
            Matrix::<Fp61>::identity(0),
            Err(LinearAlgebraError::EmptyDimension("identity dimension"))
        );
    }
}
