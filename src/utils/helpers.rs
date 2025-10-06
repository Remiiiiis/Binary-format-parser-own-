//! Вспомогательные функции

use crate::error::{ParserError, Result};
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

/// Вспомогательные функции для парсера
pub struct Helpers;

impl Helpers {
    /// Получить текущую временную метку
    pub fn current_timestamp() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
    }

    /// Форматирование времени в читаемый вид
    pub fn format_timestamp(timestamp: u64) -> String {
        let datetime = SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(timestamp);
        format!("{:?}", datetime)
    }

    /// Генерация уникального идентификатора
    pub fn generate_id() -> u32 {
        use std::sync::atomic::{AtomicU32, Ordering};
        static COUNTER: AtomicU32 = AtomicU32::new(1);
        COUNTER.fetch_add(1, Ordering::Relaxed)
    }

    /// Создание хэш-карты из пар ключ-значение
    pub fn create_string_map(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs.iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    /// Проверка, является ли строка валидным идентификатором
    pub fn is_valid_identifier(s: &str) -> bool {
        if s.is_empty() {
            return false;
        }

        let first_char = s.chars().next().unwrap();
        if !first_char.is_alphabetic() && first_char != '_' {
            return false;
        }

        s.chars().all(|c| c.is_alphanumeric() || c == '_')
    }

    /// Экранирование специальных символов в строке
    pub fn escape_string(s: &str) -> String {
        s.chars()
            .map(|c| match c {
                '\n' => "\\n".to_string(),
                '\r' => "\\r".to_string(),
                '\t' => "\\t".to_string(),
                '\\' => "\\\\".to_string(),
                '"' => "\\\"".to_string(),
                '\0' => "\\0".to_string(),
                _ if c.is_control() => format!("\\x{:02x}", c as u8),
                _ => c.to_string(),
            })
            .collect()
    }

    /// Распечатывание эскейп-последовательностей в строке
    pub fn unescape_string(s: &str) -> Result<String, String> {
        let mut result = String::new();
        let mut chars = s.chars().peekable();

        while let Some(c) = chars.next() {
            if c == '\\' {
                match chars.next() {
                    Some('n') => result.push('\n'),
                    Some('r') => result.push('\r'),
                    Some('t') => result.push('\t'),
                    Some('\\') => result.push('\\'),
                    Some('"') => result.push('"'),
                    Some('0') => result.push('\0'),
                    Some('x') => {
                        let hex1 = chars.next().ok_or("Неполная hex-последовательность")?;
                        let hex2 = chars.next().ok_or("Неполная hex-последовательность")?;
                        
                        let byte = u8::from_str_radix(&format!("{}{}", hex1, hex2), 16)
                            .map_err(|_| "Некорректная hex-последовательность")?;
                        
                        result.push(byte as char);
                    }
                    Some(c) => return Err(format!("Неизвестная escape-последовательность: \\{}", c)),
                    None => return Err("Неполная escape-последовательность".to_string()),
                }
            } else {
                result.push(c);
            }
        }

        Ok(result)
    }

    /// Разбиение пути на компоненты
    pub fn split_path(path: &str) -> Vec<String> {
        path.split('/')
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
            .collect()
    }

    /// Объединение компонентов пути
    pub fn join_path(components: &[&str]) -> String {
        components.join("/")
    }

    /// Нормализация пути (удаление . и ..)
    pub fn normalize_path(path: &str) -> Result<String, String> {
        let components = Self::split_path(path);
        let mut result = Vec::new();

        for component in components {
            match component.as_str() {
                "." => continue,
                ".." => {
                    if result.is_empty() {
                        return Err("Путь выходит за корневую директорию".to_string());
                    }
                    result.pop();
                }
                _ => result.push(component),
            }
        }

        Ok(Self::join_path(&result.iter().map(|s| s.as_str()).collect::<Vec<_>>()))
    }

    /// Поиск паттерна в данных с использованием алгоритма Бойера-Мура
    pub fn boyer_moore_search(data: &[u8], pattern: &[u8]) -> Option<usize> {
        if pattern.is_empty() || data.len() < pattern.len() {
            return None;
        }

        // Создаем таблицу смещений
        let mut skip_table = vec![pattern.len(); 256];
        for (i, &byte) in pattern.iter().enumerate() {
            skip_table[byte as usize] = pattern.len() - 1 - i;
        }

        let mut i = pattern.len() - 1;
        while i < data.len() {
            let mut j = pattern.len() - 1;
            let mut k = i;

            while j > 0 && data[k] == pattern[j] {
                j -= 1;
                k -= 1;
            }

            if j == 0 && data[k] == pattern[0] {
                return Some(k);
            }

            i += skip_table[data[i] as usize];
        }

        None
    }

    /// Поиск всех вхождений паттерна
    pub fn find_all_occurrences(data: &[u8], pattern: &[u8]) -> Vec<usize> {
        let mut result = Vec::new();
        let mut start = 0;

        while let Some(pos) = Self::boyer_moore_search(&data[start..], pattern) {
            result.push(start + pos);
            start += pos + 1;
        }

        result
    }

    /// Создание хэша для быстрого поиска
    pub fn create_lookup_hash<T: std::hash::Hash + Eq>(
        items: &[T],
    ) -> HashMap<u32, Vec<usize>> {
        let mut hash_map = HashMap::new();

        for (index, item) in items.iter().enumerate() {
            let hash = Self::simple_hash_item(item);
            hash_map.entry(hash).or_insert_with(Vec::new).push(index);
        }

        hash_map
    }

    /// Простое хэширование элемента
    fn simple_hash_item<T: std::hash::Hash>(item: &T) -> u32 {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};

        let mut hasher = DefaultHasher::new();
        item.hash(&mut hasher);
        hasher.finish() as u32
    }

    /// Валидация диапазона
    pub fn validate_range(start: usize, end: usize, max_size: usize) -> Result<(), String> {
        if start > end {
            return Err("Начальная позиция больше конечной".to_string());
        }

        if end > max_size {
            return Err("Конечная позиция превышает максимальный размер".to_string());
        }

        Ok(())
    }

    /// Безопасное чтение байтов с проверкой границ
    pub fn safe_read_bytes(
        data: &[u8],
        offset: usize,
        length: usize,
    ) -> Result<&[u8], String> {
        if offset + length > data.len() {
            return Err(format!(
                "Попытка чтения за границами данных: offset={}, length={}, data_len={}",
                offset,
                length,
                data.len()
            ));
        }

        Ok(&data[offset..offset + length])
    }

    /// Безопасное чтение одного байта
    pub fn safe_read_byte(data: &[u8], offset: usize) -> Result<u8, String> {
        if offset >= data.len() {
            return Err(format!(
                "Попытка чтения за границами данных: offset={}, data_len={}",
                offset,
                data.len()
            ));
        }

        Ok(data[offset])
    }

    /// Чтение строки до нулевого байта
    pub fn read_c_string(data: &[u8], start: usize) -> Result<(String, usize), String> {
        let mut end = start;
        
        while end < data.len() && data[end] != 0 {
            end += 1;
        }

        if end >= data.len() {
            return Err("Строка не завершена нулевым байтом".to_string());
        }

        let string_bytes = &data[start..end];
        let string = String::from_utf8_lossy(string_bytes).to_string();

        Ok((string, end + 1)) // +1 для нулевого байта
    }

    /// Форматирование байтов в hex-строку
    pub fn bytes_to_hex(data: &[u8]) -> String {
        data.iter()
            .map(|b| format!("{:02x}", b))
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// Парсинг hex-строки в байты
    pub fn hex_to_bytes(hex: &str) -> Result<Vec<u8>, String> {
        let hex = hex.replace(" ", "");
        
        if hex.len() % 2 != 0 {
            return Err("Длина hex-строки должна быть четной".to_string());
        }

        let mut bytes = Vec::new();
        for chunk in hex.as_bytes().chunks(2) {
            let hex_str = std::str::from_utf8(chunk)
                .map_err(|_| "Некорректная hex-строка")?;
            
            let byte = u8::from_str_radix(hex_str, 16)
                .map_err(|_| "Некорректная hex-строка")?;
            
            bytes.push(byte);
        }

        Ok(bytes)
    }

    /// Создание индикатора прогресса
    pub fn create_progress_indicator(current: usize, total: usize, width: usize) -> String {
        if total == 0 {
            return "".to_string();
        }

        let progress = (current as f64 / total as f64).min(1.0);
        let filled = (progress * width as f64) as usize;
        let empty = width - filled;

        format!(
            "[{}{}] {:.1}%",
            "=".repeat(filled),
            " ".repeat(empty),
            progress * 100.0
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_current_timestamp() {
        let timestamp = Helpers::current_timestamp();
        assert!(timestamp > 0);
    }

    #[test]
    fn test_format_timestamp() {
        let timestamp = 1609459200; // 2021-01-01 00:00:00 UTC
        let formatted = Helpers::format_timestamp(timestamp);
        assert!(formatted.contains("2021"));
    }

    #[test]
    fn test_generate_id() {
        let id1 = Helpers::generate_id();
        let id2 = Helpers::generate_id();
        assert!(id2 > id1);
    }

    #[test]
    fn test_is_valid_identifier() {
        assert!(Helpers::is_valid_identifier("valid_identifier"));
        assert!(Helpers::is_valid_identifier("_valid"));
        assert!(!Helpers::is_valid_identifier("123invalid"));
        assert!(!Helpers::is_valid_identifier(""));
        assert!(!Helpers::is_valid_identifier("invalid-identifier"));
    }

    #[test]
    fn test_escape_string() {
        let input = "Hello\nWorld\tTest\"Quote\\";
        let escaped = Helpers::escape_string(input);
        assert!(escaped.contains("\\n"));
        assert!(escaped.contains("\\t"));
        assert!(escaped.contains("\\\""));
        assert!(escaped.contains("\\\\"));
    }

    #[test]
    fn test_unescape_string() {
        let escaped = "Hello\\nWorld\\tTest\\\"Quote\\\\";
        let unescaped = Helpers::unescape_string(escaped).unwrap();
        assert_eq!(unescaped, "Hello\nWorld\tTest\"Quote\\");
    }

    #[test]
    fn test_split_path() {
        let components = Helpers::split_path("/path/to/file");
        assert_eq!(components, vec!["path", "to", "file"]);
    }

    #[test]
    fn test_join_path() {
        let path = Helpers::join_path(&["path", "to", "file"]);
        assert_eq!(path, "path/to/file");
    }

    #[test]
    fn test_normalize_path() {
        let normalized = Helpers::normalize_path("/path/../to/./file").unwrap();
        assert_eq!(normalized, "to/file");
    }

    #[test]
    fn test_boyer_moore_search() {
        let data = b"hello world hello";
        let pattern = b"hello";
        let pos = Helpers::boyer_moore_search(data, pattern);
        assert_eq!(pos, Some(0));
    }

    #[test]
    fn test_find_all_occurrences() {
        let data = b"hello world hello";
        let pattern = b"hello";
        let positions = Helpers::find_all_occurrences(data, pattern);
        assert_eq!(positions, vec![0, 12]);
    }

    #[test]
    fn test_validate_range() {
        assert!(Helpers::validate_range(0, 10, 20).is_ok());
        assert!(Helpers::validate_range(10, 5, 20).is_err());
        assert!(Helpers::validate_range(0, 25, 20).is_err());
    }

    #[test]
    fn test_safe_read_bytes() {
        let data = b"hello world";
        let result = Helpers::safe_read_bytes(data, 0, 5).unwrap();
        assert_eq!(result, b"hello");
        
        assert!(Helpers::safe_read_bytes(data, 10, 5).is_err());
    }

    #[test]
    fn test_safe_read_byte() {
        let data = b"hello";
        let byte = Helpers::safe_read_byte(data, 0).unwrap();
        assert_eq!(byte, b'h');
        
        assert!(Helpers::safe_read_byte(data, 10).is_err());
    }

    #[test]
    fn test_read_c_string() {
        let data = b"hello\0world\0";
        let (string, next_pos) = Helpers::read_c_string(data, 0).unwrap();
        assert_eq!(string, "hello");
        assert_eq!(next_pos, 6);
    }

    #[test]
    fn test_bytes_to_hex() {
        let data = [0x48, 0x65, 0x6c, 0x6c, 0x6f];
        let hex = Helpers::bytes_to_hex(&data);
        assert_eq!(hex, "48 65 6c 6c 6f");
    }

    #[test]
    fn test_hex_to_bytes() {
        let hex = "48 65 6c 6c 6f";
        let bytes = Helpers::hex_to_bytes(hex).unwrap();
        assert_eq!(bytes, vec![0x48, 0x65, 0x6c, 0x6c, 0x6f]);
    }

    #[test]
    fn test_create_progress_indicator() {
        let indicator = Helpers::create_progress_indicator(5, 10, 10);
        assert!(indicator.contains("50.0%"));
    }
}
