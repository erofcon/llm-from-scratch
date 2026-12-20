use tinymath::{Dot, Matrix, Vector};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Нейронная сеть с одним входом и выходом
    let neural_network = |input: &f64, weight: &f64| -> f64 { input * weight };

    let number_of_games = [8.5, 9.6, 10.0, 9.0];
    let weight = 0.1;

    let input = number_of_games[0];

    let prediction = neural_network(&input, &weight);

    println!("1. Prediction: {}", prediction);

    // 2. Нейронная сеть с несколькими входами
    let w_sum = |a: &[f64], b: &[f64]| -> f64 {
        assert_eq!(
            a.len(),
            b.len(),
            "Number of inputs and predictions do not match"
        );

        a.iter().zip(b).map(|(x, y)| x * y).sum()
    };

    let neural_network = |input: &[f64], weight: &[f64]| -> f64 { w_sum(input, weight) };

    let number_of_games = [8.5, 9.6, 10.0, 9.0];
    let wins = [0.65, 0.8, 0.8, 0.9];
    let number_of_fans = [1.2, 1.3, 0.5, 1.0];

    let weights = [0.1, 0.2, 0.0];

    let input = [number_of_games[0], wins[0], number_of_fans[0]];

    let prediction = neural_network(&input, &weights);

    println!("2. Prediction: {}", prediction);

    // Прогнозирование с несколькими выходами
    let ele_mul = |number: &f64, vector: &[f64]| -> [f64; 3] {
        let mut output = [0.0, 0.0, 0.0];

        assert_eq!(
            vector.len(),
            output.len(),
            "Number of number and vector do not match"
        );

        output
            .iter_mut()
            .zip(vector.iter())
            .for_each(|(output, &value)| *output = value * number);

        output
    };

    let neural_network = |input: &f64, weight: &[f64]| -> [f64; 3] { ele_mul(input, weight) };

    let wins = [0.65, 0.8, 0.8, 0.9];
    let input = wins[0];
    let weights = [0.3, 0.2, 0.9];

    let prediction = neural_network(&input, &weights);

    println!("3. Prediction: {:?}", prediction);

    // Прогнозирование с несколькими входами и выходами
    let vector_mat_mul = |vector: &[f64], matrix: &[[f64; 3]; 3]| -> [f64; 3] {
        assert_eq!(vector.len(), matrix.len());

        let mut output = [0.0; 3];

        for (i, _) in matrix.iter().enumerate() {
            output[i] = w_sum(vector, &matrix[i]);
        }

        output
    };

    let neural_network =
        |input: &[f64], weight: &[[f64; 3]; 3]| -> [f64; 3] { vector_mat_mul(input, weight) };

    let weights = [[0.1, 0.1, -0.3], [0.1, 0.2, 0.0], [0.0, 1.3, 0.1]];

    let number_of_games = [8.5, 9.6, 10.0, 9.0];
    let wins = [0.65, 0.8, 0.8, 0.9];
    let number_of_fans = [1.2, 1.3, 0.5, 1.0];

    let input = [number_of_games[0], wins[0], number_of_fans[0]];

    let prediction = neural_network(&input, &weights);

    println!("4. Prediction: {:?}", prediction);

    // Прогнозирование на основе прогнозов (передача результатов одной сети другому).
    // Реализация с помощью create tinymath
    let ih_wgt = Matrix::new(3, 3, vec![
        0.1, 0.2, -0.1,
        -0.1, 0.1, 0.9,
        0.1, 0.4, 0.1
    ])?;

    let hp_wgt = Matrix::new(3, 3, vec![
        0.3, 1.1, -0.3,
        0.1, 0.2, 0.0,
        0.0, 1.3, 0.1
    ],)?;

    let weights = [ih_wgt, hp_wgt];

    let number_of_games = Vector::new(vec![8.5, 9.6, 10.0, 9.0]);
    let wins =  Vector::new(vec![0.65, 0.8, 0.8, 0.9]);
    let number_of_fans = Vector::new(vec![1.2, 1.3, 0.5, 1.0]);

    let input = Vector::new(vec![number_of_games[0], wins[0], number_of_fans[0]]);

    let                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   prediction = || -> Vector {
        let hid = input.dot(&weights[0]).unwrap();
        hid.dot(&weights[1]).unwrap()
    };

    println!("5. Prediction: {:?}", prediction().as_slice());

    Ok(())
}
