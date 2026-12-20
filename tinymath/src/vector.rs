use std::ops::{Index, IndexMut};

#[derive(Debug, Clone, PartialEq)]
pub struct Vector {
    data: Vec<f64>,
}


impl Vector {
    // Создание вектора из готовых данных
    pub fn new(data: Vec<f64>) -> Self {
        Self { data }
    }

    // Создание вектора, заполненного нулями
    pub fn zeros(len: usize) -> Self {
        Self {
            data: vec![0.0; len],
        }
    }

    // Количество элементов
    pub fn len(&self) -> usize {
        self.data.len()
    }

    // Проверка на пустой вектор
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    // Безопасное получение ссылки на элемент
    pub fn get(&self, index: usize) -> Option<&f64> {
        self.data.get(index)
    }

    // Безопасное получение изменяемой ссылки
    pub fn get_mut(&mut self, index: usize) -> Option<&mut f64> {
        self.data.get_mut(index)
    }

    // Получение среза данных
    pub fn as_slice(&self) -> &[f64] {
        &self.data
    }

    // Получение изменяемого среза
    pub fn as_mut_slice(&mut self) -> &mut [f64] {
        &mut self.data
    }
}

// Обычная индексация: vector[0]
impl Index<usize> for Vector {
    type Output = f64;

    fn index(&self, index: usize) -> &Self::Output {
        &self.data[index]
    }
}

// Изменяемая индексация: vector[0] = 5.0
impl IndexMut<usize> for Vector {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.data[index]
    }
}