//! Утилиты

pub mod bitops;
pub mod endian;
pub mod helpers;

/// Общие утилиты для работы с данными
pub mod common {
    use crate::error::Result;
    
    /// Выравнивание размера до границы
    pub fn align_to(size: usize, alignment: usize) -> usize {
        if alignment == 0 {
            size
        } else {
            (size + alignment - 1) & !(alignment - 1)
        }
    }
    
    /// Проверка, является ли число степенью двойки
    pub fn is_power_of_two(n: usize) -> bool {
        n != 0 && (n & (n - 1)) == 0
    }
    
    /// Получение следующей степени двойки
    pub fn next_power_of_two(n: usize) -> usize {
        if n == 0 {
            1
        } else {
            1 << (64 - (n - 1).leading_zeros())
        }
    }
    
    /// Вычисление хэша для данных
    pub fn simple_hash(data: &[u8]) -> u32 {
        data.iter().fold(0u32, |acc, &byte| {
            acc.wrapping_mul(31).wrapping_add(byte as u32)
        })
    }
    
    /// Сравнение массивов байтов
    pub fn bytes_equal(a: &[u8], b: &[u8]) -> bool {
        a.len() == b.len() && a.iter().zip(b.iter()).all(|(x, y)| x == y)
    }
    
    /// Поиск подпоследовательности в данных
    pub fn find_subsequence(data: &[u8], pattern: &[u8]) -> Option<usize> {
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
    
    /// Разбиение данных на блоки
    pub fn chunk_data(data: &[u8], chunk_size: usize) -> Vec<&[u8]> {
        data.chunks(chunk_size).collect()
    }
    
    /// Объединение блоков данных
    pub fn combine_chunks(chunks: &[&[u8]]) -> Vec<u8> {
        chunks.iter().flat_map(|chunk| chunk.iter().copied()).collect()
    }
    
    /// Проверка валидности UTF-8
    pub fn is_valid_utf8(data: &[u8]) -> bool {
        std::str::from_utf8(data).is_ok()
    }
    
    /// Безопасное преобразование в UTF-8
    pub fn to_utf8_lossy(data: &[u8]) -> String {
        String::from_utf8_lossy(data).to_string()
    }
    
    /// Форматирование размера в человекочитаемом виде
    pub fn format_size(size: usize) -> String {
        const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
        let mut size = size as f64;
        let mut unit_index = 0;
        
        while size >= 1024.0 && unit_index < UNITS.len() - 1 {
            size /= 1024.0;
            unit_index += 1;
        }
        
        if unit_index == 0 {
            format!("{} {}", size as usize, UNITS[unit_index])
        } else {
            format!("{:.2} {}", size, UNITS[unit_index])
        }
    }
    
    /// Проверка магических чисел
    pub fn check_magic_number(data: &[u8], magic: &[u8]) -> bool {
        if data.len() < magic.len() {
            false
        } else {
            &data[0..magic.len()] == magic
        }
    }
    
    /// Извлечение магического числа
    pub fn extract_magic_number(data: &[u8], length: usize) -> Result<Vec<u8>> {
        if data.len() < length {
            Err(crate::error::ParserError::Parsing(
                crate::error::parser::ParsingError::InsufficientData {
                    required: length,
                    available: data.len(),
                }
            ))
        } else {
            Ok(data[0..length].to_vec())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_align_to() {
        assert_eq!(common::align_to(5, 4), 8);
        assert_eq!(common::align_to(8, 4), 8);
        assert_eq!(common::align_to(10, 4), 12);
        assert_eq!(common::align_to(0, 4), 0);
    }

    #[test]
    fn test_is_power_of_two() {
        assert!(common::is_power_of_two(1));
        assert!(common::is_power_of_two(2));
        assert!(common::is_power_of_two(4));
        assert!(common::is_power_of_two(8));
        assert!(!common::is_power_of_two(3));
        assert!(!common::is_power_of_two(5));
        assert!(!common::is_power_of_two(0));
    }

    #[test]
    fn test_next_power_of_two() {
        assert_eq!(common::next_power_of_two(0), 1);
        assert_eq!(common::next_power_of_two(1), 1);
        assert_eq!(common::next_power_of_two(2), 2);
        assert_eq!(common::next_power_of_two(3), 4);
        assert_eq!(common::next_power_of_two(5), 8);
        assert_eq!(common::next_power_of_two(8), 8);
    }

    #[test]
    fn test_simple_hash() {
        let data1 = b"hello";
        let data2 = b"hello";
        let data3 = b"world";
        
        let hash1 = common::simple_hash(data1);
        let hash2 = common::simple_hash(data2);
        let hash3 = common::simple_hash(data3);
        
        assert_eq!(hash1, hash2);
        assert_ne!(hash1, hash3);
    }

    #[test]
    fn test_bytes_equal() {
        assert!(common::bytes_equal(b"hello", b"hello"));
        assert!(!common::bytes_equal(b"hello", b"world"));
        assert!(!common::bytes_equal(b"hello", b"hell"));
        assert!(common::bytes_equal(b"", b""));
    }

    #[test]
    fn test_find_subsequence() {
        let data = b"hello world";
        assert_eq!(common::find_subsequence(data, b"world"), Some(6));
        assert_eq!(common::find_subsequence(data, b"hello"), Some(0));
        assert_eq!(common::find_subsequence(data, b"xyz"), None);
        assert_eq!(common::find_subsequence(data, b""), None);
    }

    #[test]
    fn test_chunk_data() {
        let data = b"123456789";
        let chunks = common::chunk_data(data, 3);
        assert_eq!(chunks.len(), 3);
        assert_eq!(chunks[0], b"123");
        assert_eq!(chunks[1], b"456");
        assert_eq!(chunks[2], b"789");
    }

    #[test]
    fn test_combine_chunks() {
        let chunks = vec![b"123", b"456", b"789"];
        let combined = common::combine_chunks(&chunks);
        assert_eq!(combined, b"123456789");
    }

    #[test]
    fn test_is_valid_utf8() {
        assert!(common::is_valid_utf8(b"hello"));
        assert!(common::is_valid_utf8("привет".as_bytes()));
        assert!(!common::is_valid_utf8(&[0xFF, 0xFE]));
    }

    #[test]
    fn test_format_size() {
        assert_eq!(common::format_size(1024), "1.00 KB");
        assert_eq!(common::format_size(1536), "1.50 KB");
        assert_eq!(common::format_size(1048576), "1.00 MB");
        assert_eq!(common::format_size(512), "512 B");
    }

    #[test]
    fn test_check_magic_number() {
        let data = b"BFMTtest";
        assert!(common::check_magic_number(data, b"BFMT"));
        assert!(!common::check_magic_number(data, b"WRONG"));
        assert!(!common::check_magic_number(data, b"BFMTtesttoolong"));
    }

    #[test]
    fn test_extract_magic_number() {
        let data = b"BFMTtest";
        let magic = common::extract_magic_number(data, 4).unwrap();
        assert_eq!(magic, b"BFMT");
        
        assert!(common::extract_magic_number(data, 10).is_err());
    }
}
