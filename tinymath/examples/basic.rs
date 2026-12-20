use tinymath::{dot, Matrix, Vector};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Матрица A: 2 × 3
    let a = Matrix::new(
        2,
        3,
        vec![
            1.0, 2.0, 3.0,
            4.0, 5.0, 6.0,
        ],
    )?;

    // Матрица B: 3 × 2
    let b = Matrix::new(
        3,
        2,
        vec![
            7.0, 8.0,
            9.0, 10.0,
            11.0, 12.0,
        ],
    )?;

    // Вектор
    let v = Vector::new(vec![1.0, 2.0, 3.0]);

    // Vector · Vector
    let vector_vector = dot(
        &v,
        &Vector::new(vec![4.0, 5.0, 6.0]),
    )?;

    // Matrix · Matrix
    let matrix_matrix = dot(&a, &b)?;

    // Matrix · Vector
    let matrix_vector = dot(&a, &v)?;

    // Vector · Matrix
    let vector_matrix = dot(&v, &b)?;

    println!("Vector · Vector: {:?}", vector_vector);
    println!("Matrix · Matrix: {:?}", matrix_matrix);
    println!("Matrix · Vector: {:?}", matrix_vector);
    println!("Vector · Matrix: {:?}", vector_matrix);

    Ok(())
}