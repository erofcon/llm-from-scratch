fn main() {
    // Простейшая форма нейронного обучения
    // Обучение методом "холодно/горячо"

    // 1. Чистая сеть

    let mut weight = 0.1;

    fn neural_network(input: &f64, weight: &f64) -> f64 {
        input * weight
    }

    // 2. Прогнозирование: получение прогноза и вычисление ошибки
    let number_of_games = [0.5];
    let win_or_lose_binary = [1.0];

    let input = number_of_games[0];
    let goal = win_or_lose_binary[0];

    let pred = neural_network(&input, &weight);

    let error = (pred - goal).powi(2);

    println!("1. Error: {}", error);

    // 3. Сравнение: получение прогноза с увеличением значения веса и вычисление ошибки
    let up_lr = 0.1;

    let p_up = neural_network(&input, &weight) + up_lr;
    let e_up = (p_up - goal).powi(2);

    println!("2. Error: {}", e_up);

    // 4. Сравнение: получение прогноза с уменьшением значения веса и вычисление ошибки
    let dn_lr = 0.1;

    let p_dn = neural_network(&input, &weight) - dn_lr;
    let e_dn = (p_dn - goal).powi(2);

    println!("3. Error: {}", e_dn);

    // 5. Сравнение + Обучение: сравнение ошибок и выбор нового значения веса
    if error > e_dn || error > e_up {
        if e_dn < e_up {
            weight -= dn_lr;
        } else if e_dn > e_up {
            weight -= up_lr;
        }
    }

    println!("4. Weight: {}", weight);

    // Реализация обучения методом холодно\горячо
    let mut weight: f64 = 0.5;
    let input: f64 = 0.5;
    let goal_prediction: f64 = 0.8;

    let step_amount: f64 = 0.001; // шаг изменения веса в каждой итерации

    for _ in 0..1101 {
        let prediction = input * weight;
        let error = (prediction - goal_prediction).powi(2);

        println!("Error: {error} Prediction: {prediction}");

        // Пробуем увеличить вес
        let up_pred = input * (weight + step_amount);
        let up_error = (goal_prediction - up_pred).powi(2);

        // Пробуем уменьшить вес
        let down_pred = input * (weight - step_amount);
        let down_error = (goal_prediction - down_pred).powi(2);

        if down_error < up_error {
            weight -= step_amount;
        } else {
            weight += step_amount;
        }
    }

    // Вычисление направления и величины из ошибки
    // Реализация градиентного спуска
    println!("\nGradient Descent \n");

    let mut weight: f64 = 0.5;
    let goal_prediction: f64 = 0.8;
    let input: f64 = 5.0;

    for _ in 0..20 {
        let prediction = input * weight;
        let error = (prediction - goal_prediction).powi(2);
        let delta = prediction - goal_prediction;
        let weight_delta = delta * input;
        weight -= weight_delta;

        println!("Error: {error} Prediction: {prediction}");
    }

    // Добавление Альфа-коэффицента
    println!("\nAlpha \n");

    let mut weight: f64 = 0.5;
    let goal_prediction: f64 = 0.8;
    let input: f64 = 5.0;
    let alpha: f64 = 0.05;

    for _ in 0..20 {
        let prediction = input * weight;
        let error = (prediction - goal_prediction).powi(2);
        let derivative = input * (prediction - goal_prediction);
        weight -= alpha * derivative;

        println!("Error: {error} Prediction: {prediction}");
    }
}
