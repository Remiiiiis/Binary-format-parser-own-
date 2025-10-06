//! Битовые операции

use bitvec::prelude::*;

/// Операции с битами
pub struct BitOps;

impl BitOps {
    /// Установить бит в позиции
    pub fn set_bit(data: &mut [u8], position: usize, value: bool) -> Result<(), String> {
        if position >= data.len() * 8 {
            return Err(format!("Позиция {} выходит за границы данных", position));
        }

        let byte_index = position / 8;
        let bit_index = position % 8;
        
        if value {
            data[byte_index] |= 1 << bit_index;
        } else {
            data[byte_index] &= !(1 << bit_index);
        }
        
        Ok(())
    }

    /// Получить бит в позиции
    pub fn get_bit(data: &[u8], position: usize) -> Result<bool, String> {
        if position >= data.len() * 8 {
            return Err(format!("Позиция {} выходит за границы данных", position));
        }

        let byte_index = position / 8;
        let bit_index = position % 8;
        
        Ok((data[byte_index] >> bit_index) & 1 != 0)
    }

    /// Подсчитать количество установленных битов
    pub fn count_bits(data: &[u8]) -> usize {
        data.iter().map(|&byte| byte.count_ones() as usize).sum()
    }

    /// Подсчитать количество установленных битов в диапазоне
    pub fn count_bits_range(data: &[u8], start: usize, end: usize) -> Result<usize, String> {
        if start >= end || end > data.len() * 8 {
            return Err("Некорректный диапазон".to_string());
        }

        let mut count = 0;
        for position in start..end {
            if Self::get_bit(data, position)? {
                count += 1;
            }
        }
        
        Ok(count)
    }

    /// Инвертировать биты
    pub fn invert_bits(data: &mut [u8]) {
        for byte in data.iter_mut() {
            *byte = !*byte;
        }
    }

    /// Инвертировать биты в диапазоне
    pub fn invert_bits_range(data: &mut [u8], start: usize, end: usize) -> Result<(), String> {
        if start >= end || end > data.len() * 8 {
            return Err("Некорректный диапазон".to_string());
        }

        for position in start..end {
            let current = Self::get_bit(data, position)?;
            Self::set_bit(data, position, !current)?;
        }
        
        Ok(())
    }

    /// Циклический сдвиг влево
    pub fn rotate_left(data: &mut [u8], positions: usize) {
        if data.is_empty() || positions == 0 {
            return;
        }

        let total_bits = data.len() * 8;
        let positions = positions % total_bits;
        
        if positions == 0 {
            return;
        }

        // Создаем временный массив для хранения битов
        let mut temp = BitVec::<u8, Lsb0>::from_slice(data);
        
        // Выполняем циклический сдвиг
        temp.rotate_left(positions);
        
        // Копируем результат обратно
        data.copy_from_slice(&temp.as_raw_slice()[..data.len()]);
    }

    /// Циклический сдвиг вправо
    pub fn rotate_right(data: &mut [u8], positions: usize) {
        if data.is_empty() || positions == 0 {
            return;
        }

        let total_bits = data.len() * 8;
        let positions = positions % total_bits;
        
        if positions == 0 {
            return;
        }

        // Создаем временный массив для хранения битов
        let mut temp = BitVec::<u8, Lsb0>::from_slice(data);
        
        // Выполняем циклический сдвиг
        temp.rotate_right(positions);
        
        // Копируем результат обратно
        data.copy_from_slice(&temp.as_raw_slice()[..data.len()]);
    }

    /// Поиск первого установленного бита
    pub fn find_first_set_bit(data: &[u8]) -> Option<usize> {
        for (byte_index, &byte) in data.iter().enumerate() {
            if byte != 0 {
                let bit_index = byte.trailing_zeros() as usize;
                return Some(byte_index * 8 + bit_index);
            }
        }
        None
    }

    /// Поиск последнего установленного бита
    pub fn find_last_set_bit(data: &[u8]) -> Option<usize> {
        for (byte_index, &byte) in data.iter().enumerate().rev() {
            if byte != 0 {
                let bit_index = 7 - byte.leading_zeros() as usize;
                return Some(byte_index * 8 + bit_index);
            }
        }
        None
    }

    /// Проверка, все ли биты установлены
    pub fn all_bits_set(data: &[u8]) -> bool {
        data.iter().all(|&byte| byte == 0xFF)
    }

    /// Проверка, все ли биты сброшены
    pub fn all_bits_clear(data: &[u8]) -> bool {
        data.iter().all(|&byte| byte == 0)
    }

    /// Установка всех битов
    pub fn set_all_bits(data: &mut [u8]) {
        data.fill(0xFF);
    }

    /// Сброс всех битов
    pub fn clear_all_bits(data: &mut [u8]) {
        data.fill(0);
    }

    /// Копирование битов между массивами
    pub fn copy_bits(
        src: &[u8],
        src_start: usize,
        dst: &mut [u8],
        dst_start: usize,
        count: usize,
    ) -> Result<(), String> {
        if src_start + count > src.len() * 8 {
            return Err("Источник выходит за границы".to_string());
        }
        
        if dst_start + count > dst.len() * 8 {
            return Err("Назначение выходит за границы".to_string());
        }

        for i in 0..count {
            let bit = Self::get_bit(src, src_start + i)?;
            Self::set_bit(dst, dst_start + i, bit)?;
        }
        
        Ok(())
    }

    /// Сравнение битовых массивов
    pub fn compare_bits(a: &[u8], b: &[u8]) -> bool {
        if a.len() != b.len() {
            return false;
        }
        
        a.iter().zip(b.iter()).all(|(x, y)| x == y)
    }

    /// Поиск паттерна в битах
    pub fn find_bit_pattern(data: &[u8], pattern: &[u8]) -> Option<usize> {
        if pattern.is_empty() || data.len() < pattern.len() {
            return None;
        }

        for i in 0..=data.len() - pattern.len() {
            if &data[i..i + pattern.len()] == pattern {
                return Some(i);
            }
        }
        
        None
    }

    /// Извлечение битового поля
    pub fn extract_bit_field(data: &[u8], start: usize, length: usize) -> Result<Vec<u8>, String> {
        if start + length > data.len() * 8 {
            return Err("Диапазон выходит за границы данных".to_string());
        }

        let mut result = Vec::new();
        let mut remaining_bits = length;
        let mut current_bit = start;

        while remaining_bits > 0 {
            let byte_index = current_bit / 8;
            let bit_index = current_bit % 8;
            let bits_in_byte = 8 - bit_index;
            let bits_to_extract = remaining_bits.min(bits_in_byte);

            let mask = (1 << bits_to_extract) - 1;
            let extracted_bits = (data[byte_index] >> bit_index) & mask;

            if bits_to_extract == 8 && bit_index == 0 {
                result.push(extracted_bits);
            } else {
                // Нужно объединить биты с предыдущим байтом
                if !result.is_empty() && bit_index != 0 {
                    let last_byte = result.last_mut().unwrap();
                    *last_byte |= extracted_bits << (8 - bit_index);
                } else {
                    result.push(extracted_bits);
                }
            }

            current_bit += bits_to_extract;
            remaining_bits -= bits_to_extract;
        }

        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_set_get_bit() {
        let mut data = vec![0u8; 2];
        
        BitOps::set_bit(&mut data, 0, true).unwrap();
        BitOps::set_bit(&mut data, 8, true).unwrap();
        BitOps::set_bit(&mut data, 15, true).unwrap();
        
        assert!(BitOps::get_bit(&data, 0).unwrap());
        assert!(BitOps::get_bit(&data, 8).unwrap());
        assert!(BitOps::get_bit(&data, 15).unwrap());
        assert!(!BitOps::get_bit(&data, 1).unwrap());
        assert!(!BitOps::get_bit(&data, 7).unwrap());
    }

    #[test]
    fn test_count_bits() {
        let data = vec![0xFFu8, 0x00u8, 0xAAu8];
        assert_eq!(BitOps::count_bits(&data), 8 + 0 + 4);
    }

    #[test]
    fn test_count_bits_range() {
        let data = vec![0xFFu8, 0x00u8, 0xAAu8];
        assert_eq!(BitOps::count_bits_range(&data, 0, 8).unwrap(), 8);
        assert_eq!(BitOps::count_bits_range(&data, 8, 16).unwrap(), 0);
        assert_eq!(BitOps::count_bits_range(&data, 16, 24).unwrap(), 4);
    }

    #[test]
    fn test_invert_bits() {
        let mut data = vec![0x55u8, 0xAAu8];
        BitOps::invert_bits(&mut data);
        assert_eq!(data, vec![0xAAu8, 0x55u8]);
    }

    #[test]
    fn test_rotate_left() {
        let mut data = vec![0x80u8, 0x00u8]; // 10000000 00000000
        BitOps::rotate_left(&mut data, 1);
        assert_eq!(data, vec![0x00u8, 0x01u8]); // 00000000 00000001
    }

    #[test]
    fn test_rotate_right() {
        let mut data = vec![0x00u8, 0x01u8]; // 00000000 00000001
        BitOps::rotate_right(&mut data, 1);
        assert_eq!(data, vec![0x80u8, 0x00u8]); // 10000000 00000000
    }

    #[test]
    fn test_find_first_set_bit() {
        let data = vec![0x00u8, 0x08u8, 0x00u8];
        assert_eq!(BitOps::find_first_set_bit(&data), Some(11));
    }

    #[test]
    fn test_find_last_set_bit() {
        let data = vec![0x00u8, 0x08u8, 0x80u8];
        assert_eq!(BitOps::find_last_set_bit(&data), Some(23));
    }

    #[test]
    fn test_all_bits_set() {
        assert!(BitOps::all_bits_set(&[0xFF, 0xFF]));
        assert!(!BitOps::all_bits_set(&[0xFF, 0x00]));
    }

    #[test]
    fn test_all_bits_clear() {
        assert!(BitOps::all_bits_clear(&[0x00, 0x00]));
        assert!(!BitOps::all_bits_clear(&[0x00, 0xFF]));
    }

    #[test]
    fn test_copy_bits() {
        let src = vec![0xAAu8, 0x55u8]; // 10101010 01010101
        let mut dst = vec![0x00u8, 0x00u8];
        
        BitOps::copy_bits(&src, 0, &mut dst, 0, 8).unwrap();
        assert_eq!(dst[0], 0xAA);
        assert_eq!(dst[1], 0x00);
    }

    #[test]
    fn test_compare_bits() {
        let a = vec![0xAAu8, 0x55u8];
        let b = vec![0xAAu8, 0x55u8];
        let c = vec![0xAAu8, 0x56u8];
        
        assert!(BitOps::compare_bits(&a, &b));
        assert!(!BitOps::compare_bits(&a, &c));
    }

    #[test]
    fn test_find_bit_pattern() {
        let data = vec![0xAAu8, 0x55u8, 0xAAu8];
        let pattern = vec![0x55u8, 0xAAu8];
        
        assert_eq!(BitOps::find_bit_pattern(&data, &pattern), Some(1));
        assert_eq!(BitOps::find_bit_pattern(&data, &[0xFFu8]), None);
    }

    #[test]
    fn test_extract_bit_field() {
        let data = vec![0xAAu8, 0x55u8]; // 10101010 01010101
        let result = BitOps::extract_bit_field(&data, 4, 8).unwrap();
        assert_eq!(result, vec![0xA5u8]); // 10100101
    }
}
