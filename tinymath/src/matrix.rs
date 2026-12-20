use std::ops::{Index, IndexMut};

use crate::error::ShapeError;

#[derive(Debug, Clone, PartialEq)]
pub struct Matrix {
    rows: usize,
    cols: usize,
    data: Vec<f64>,
}


impl Matrix {

    // Вычисление индекса в одномерном массиве
    fn offset(&self, row: usize, col: usize) -> Option<usize> {
        if row < self.rows && col < self.cols {
            Some(row * self.cols + col)
        } else {
            None
        }
    }


    // Создание матрицы из готовых данных
    pub fn new(
        rows: usize,
        cols: usize,
        data: Vec<f64>,
    ) -> Result<Self, ShapeError> {
        let expected = rows
            .checked_mul(cols)
            .ok_or(ShapeError::DimensionOverflow)?;

        if data.len() != expected {
            return Err(ShapeError::DataLengthMismatch {
                expected,
                actual: data.len(),
            });
        }

        Ok(Self {
            rows,
            cols,
            data,
        })
    }

    // Создание матрицы, заполненной нулями
    pub fn zeros(
        rows: usize,
        cols: usize,
    ) -> Result<Self, ShapeError> {
        let len = rows
            .checked_mul(cols)
            .ok_or(ShapeError::DimensionOverflow)?;

        Ok(Self {
            rows,
            cols,
            data: vec![0.0; len],
        })
    }

    // Количество строк
    pub fn rows(&self) -> usize {
        self.rows
    }

    // Количество столбцов
    pub fn cols(&self) -> usize {
        self.cols
    }

    // Размерность матрицы
    pub fn shape(&self) -> (usize, usize) {
        (self.rows, self.cols)
    }

    // Получение среза данных
    pub fn as_slice(&self) -> &[f64] {
        &self.data
    }

    // Получение изменяемого среза
    pub fn as_mut_slice(&mut self) -> &mut [f64] {
        &mut self.data
    }

    // Безопасное получение элемента
    pub fn get(&self, row: usize, col: usize) -> Option<&f64> {
        let index = self.offset(row, col)?;

        Some(&self.data[index])
    }

    // Безопасное получение изменяемого элемента
    pub fn get_mut(
        &mut self,
        row: usize,
        col: usize,
    ) -> Option<&mut f64> {
        let index = self.offset(row, col)?;

        Some(&mut self.data[index])
    }
}

// Индексация: matrix[(row, col)]
impl Index<(usize, usize)> for Matrix {
    type Output = f64;

    fn index(&self, (row, col): (usize, usize)) -> &Self::Output {
        let index = self.offset(row, col).unwrap_or_else(|| {
            panic!(
                "Matrix index ({row}, {col}) out of bounds \
                 for shape ({}, {})",
                self.rows,
                self.cols
            )
        });

        &self.data[index]
    }
}

// Изменяемая индексация
impl IndexMut<(usize, usize)> for Matrix {
    fn index_mut(
        &mut self,
        (row, col): (usize, usize),
    ) -> &mut Self::Output {
        let index = self.offset(row, col).unwrap_or_else(|| {
            panic!(
                "Matrix index ({row}, {col}) out of bounds \
                 for shape ({}, {})",
                self.rows,
                self.cols
            )
        });

        &mut self.data[index]
    }
}