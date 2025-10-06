//! Утилиты парсинга

use crate::error::{parser::ParsingError, Result};
use nom::{
    bytes::complete::{tag, take},
    number::complete::{le_u32, le_u16, le_u8},
    sequence::{tuple, preceded},
    combinator::{map, verify},
    IResult,
};

/// Опции парсинга
#[derive(Debug, Clone, Default)]
pub struct ParseOptions {
    /// Игнорировать ошибки CRC
    pub ignore_crc_errors: bool,
    /// Максимальная глубина вложенности
    pub max_nesting_depth: usize,
    /// Дополнительные метаданные для валидации
    pub additional_metadata: Option<serde_json::Value>,
}

impl ParseOptions {
    /// Создать новые опции парсинга
    pub fn new() -> Self {
        Self::default()
    }

    /// Игнорировать ошибки CRC
    pub fn ignore_crc_errors(mut self, ignore: bool) -> Self {
        self.ignore_crc_errors = ignore;
        self
    }

    /// Установить максимальную глубину вложенности
    pub fn max_nesting_depth(mut self, depth: usize) -> Self {
        self.max_nesting_depth = depth;
        self
    }
}

/// Парсинг размера с проверкой
pub fn parse_size_with_limit(input: &[u8], max_size: usize) -> Result<(&[u8], usize), ParsingError> {
    let result = size_with_limit_parser(input, max_size);
    
    match result {
        Ok((remaining, size)) => Ok((remaining, size)),
        Err(nom::Err::Incomplete(_)) => {
            Err(ParsingError::InsufficientData {
                required: 4,
                available: input.len(),
            })
        }
        Err(nom::Err::Error(e)) | Err(nom::Err::Failure(e)) => {
            Err(ParsingError::InvalidLength {
                length: 0,
                expected: max_size,
                position: e.input.len(),
            })
        }
    }
}

/// Парсер размера с ограничением
fn size_with_limit_parser(input: &[u8], max_size: usize) -> IResult<&[u8], usize> {
    let (input, size) = le_u32(input)?;
    let size = size as usize;
    
    if size > max_size {
        return Err(nom::Err::Failure(nom::error::Error::new(
            input,
            nom::error::ErrorKind::Verify
        )));
    }
    
    Ok((input, size))
}

/// Парсинг строки с ограничением длины
pub fn parse_string_with_limit(input: &[u8], max_length: usize) -> Result<(&[u8], String), ParsingError> {
    let result = string_with_limit_parser(input, max_length);
    
    match result {
        Ok((remaining, string)) => Ok((remaining, string)),
        Err(nom::Err::Incomplete(_)) => {
            Err(ParsingError::InsufficientData {
                required: 4,
                available: input.len(),
            })
        }
        Err(nom::Err::Error(e)) | Err(nom::Err::Failure(e)) => {
            Err(ParsingError::InvalidLength {
                length: 0,
                expected: max_length,
                position: e.input.len(),
            })
        }
    }
}

/// Парсер строки с ограничением длины
fn string_with_limit_parser(input: &[u8], max_length: usize) -> IResult<&[u8], String> {
    let (input, length) = verify(le_u32, |&len| len as usize <= max_length)(input)?;
    let (input, string_bytes) = take(length)(input)?;
    
    let string = String::from_utf8_lossy(string_bytes).to_string();
    Ok((input, string))
}

/// Парсинг массива байтов с ограничением
pub fn parse_bytes_with_limit(input: &[u8], max_size: usize) -> Result<(&[u8], Vec<u8>), ParsingError> {
    let result = bytes_with_limit_parser(input, max_size);
    
    match result {
        Ok((remaining, bytes)) => Ok((remaining, bytes)),
        Err(nom::Err::Incomplete(_)) => {
            Err(ParsingError::InsufficientData {
                required: 4,
                available: input.len(),
            })
        }
        Err(nom::Err::Error(e)) | Err(nom::Err::Failure(e)) => {
            Err(ParsingError::InvalidLength {
                length: 0,
                expected: max_size,
                position: e.input.len(),
            })
        }
    }
}

/// Парсер массива байтов с ограничением
fn bytes_with_limit_parser(input: &[u8], max_size: usize) -> IResult<&[u8], Vec<u8>> {
    let (input, length) = verify(le_u32, |&len| len as usize <= max_size)(input)?;
    let (input, bytes) = take(length)(input)?;
    
    Ok((input, bytes.to_vec()))
}

/// Парсинг с проверкой контрольной суммы
pub fn parse_with_checksum<T, F>(
    input: &[u8],
    parser: F,
    expected_checksum: u32,
) -> Result<(&[u8], T), ParsingError>
where
    F: Fn(&[u8]) -> IResult<&[u8], T>,
{
    let result = parser(input);
    
    match result {
        Ok((remaining, value)) => {
            // Вычисляем контрольную сумму для прочитанных данных
            let read_data = &input[..input.len() - remaining.len()];
            let actual_checksum = calculate_simple_checksum(read_data);
            
            if actual_checksum != expected_checksum {
                return Err(ParsingError::InvalidData {
                    position: 0,
                    message: format!(
                        "Несоответствие контрольной суммы: ожидался 0x{:08x}, получен 0x{:08x}",
                        expected_checksum,
                        actual_checksum
                    ),
                });
            }
            
            Ok((remaining, value))
        }
        Err(nom::Err::Incomplete(_)) => {
            Err(ParsingError::InsufficientData {
                required: 1,
                available: input.len(),
            })
        }
        Err(nom::Err::Error(e)) | Err(nom::Err::Failure(e)) => {
            Err(ParsingError::InvalidData {
                position: e.input.len(),
                message: format!("Ошибка парсинга: {:?}", e.code),
            })
        }
    }
}

/// Простое вычисление контрольной суммы
pub fn calculate_simple_checksum(data: &[u8]) -> u32 {
    data.iter().fold(0u32, |acc, &byte| acc.wrapping_add(byte as u32))
}

/// Парсинг с подсчетом глубины вложенности
pub fn parse_with_nesting_depth<T, F>(
    input: &[u8],
    parser: F,
    max_depth: usize,
    current_depth: usize,
) -> Result<(&[u8], T), ParsingError>
where
    F: Fn(&[u8]) -> IResult<&[u8], T>,
{
    if current_depth > max_depth {
        return Err(ParsingError::ParserStackOverflow { depth: current_depth });
    }
    
    let result = parser(input);
    
    match result {
        Ok((remaining, value)) => Ok((remaining, value)),
        Err(nom::Err::Incomplete(_)) => {
            Err(ParsingError::InsufficientData {
                required: 1,
                available: input.len(),
            })
        }
        Err(nom::Err::Error(e)) | Err(nom::Err::Failure(e)) => {
            Err(ParsingError::InvalidData {
                position: e.input.len(),
                message: format!("Ошибка парсинга на глубине {}: {:?}", current_depth, e.code),
            })
        }
    }
}

/// Парсинг с логированием
pub fn parse_with_logging<T, F>(
    input: &[u8],
    parser: F,
    context: &str,
) -> Result<(&[u8], T), ParsingError>
where
    F: Fn(&[u8]) -> IResult<&[u8], T>,
{
    log::debug!("Начинаем парсинг {}: {} байт", context, input.len());
    
    let result = parser(input);
    
    match result {
        Ok((remaining, value)) => {
            let parsed_bytes = input.len() - remaining.len();
            log::debug!("Успешно распарсено {}: {} байт", context, parsed_bytes);
            Ok((remaining, value))
        }
        Err(nom::Err::Incomplete(_)) => {
            log::warn!("Недостаточно данных для парсинга {}: требуется больше, доступно {}", context, input.len());
            Err(ParsingError::InsufficientData {
                required: input.len() + 1,
                available: input.len(),
            })
        }
        Err(nom::Err::Error(e)) | Err(nom::Err::Failure(e)) => {
            log::error!("Ошибка парсинга {}: {:?}", context, e.code);
            Err(ParsingError::InvalidData {
                position: e.input.len(),
                message: format!("Ошибка парсинга {}: {:?}", context, e.code),
            })
        }
    }
}

/// Парсинг с откатом (rollback)
pub fn parse_with_rollback<T, F>(
    input: &[u8],
    parser: F,
) -> Result<(&[u8], T), ParsingError>
where
    F: Fn(&[u8]) -> IResult<&[u8], T>,
{
    let original_input = input;
    let result = parser(input);
    
    match result {
        Ok((remaining, value)) => Ok((remaining, value)),
        Err(_) => {
            // Возвращаем исходный input в случае ошибки
            Ok((original_input, unsafe { std::mem::zeroed() }))
        }
    }
}

/// Вспомогательные функции для работы с битами
pub mod bit_utils {
    use super::*;
    use bitvec::prelude::*;

    /// Парсинг битового поля
    pub fn parse_bit_field(input: &[u8], bit_count: usize) -> Result<(&[u8], BitVec<u8, Lsb0>), ParsingError> {
        let byte_count = (bit_count + 7) / 8;
        
        if input.len() < byte_count {
            return Err(ParsingError::InsufficientData {
                required: byte_count,
                available: input.len(),
            });
        }
        
        let (remaining, bytes) = take(byte_count)(input)?;
        let mut bitvec = BitVec::<u8, Lsb0>::from_slice(bytes);
        bitvec.truncate(bit_count);
        
        Ok((remaining, bitvec))
    }

    /// Парсинг отдельных битов
    pub fn parse_bits(input: &[u8], bit_positions: &[usize]) -> Result<(&[u8], Vec<bool>), ParsingError> {
        let max_pos = bit_positions.iter().max().copied().unwrap_or(0);
        let byte_count = (max_pos + 8) / 8;
        
        if input.len() < byte_count {
            return Err(ParsingError::InsufficientData {
                required: byte_count,
                available: input.len(),
            });
        }
        
        let (remaining, bytes) = take(byte_count)(input)?;
        let bitvec = BitVec::<u8, Lsb0>::from_slice(bytes);
        
        let bits: Vec<bool> = bit_positions.iter()
            .map(|&pos| bitvec.get(pos).map(|bit| *bit).unwrap_or(false))
            .collect();
        
        Ok((remaining, bits))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_size_with_limit() {
        let data = vec![4, 0, 0, 0]; // size = 4
        let (remaining, size) = parse_size_with_limit(&data, 10).unwrap();
        assert_eq!(remaining.len(), 0);
        assert_eq!(size, 4);
    }

    #[test]
    fn test_parse_size_with_limit_exceeded() {
        let data = vec![20, 0, 0, 0]; // size = 20
        assert!(parse_size_with_limit(&data, 10).is_err());
    }

    #[test]
    fn test_parse_string_with_limit() {
        let mut data = Vec::new();
        data.extend_from_slice(&4u32.to_le_bytes()); // length = 4
        data.extend_from_slice(b"test");
        
        let (remaining, string) = parse_string_with_limit(&data, 10).unwrap();
        assert_eq!(remaining.len(), 0);
        assert_eq!(string, "test");
    }

    #[test]
    fn test_parse_string_with_limit_exceeded() {
        let mut data = Vec::new();
        data.extend_from_slice(&20u32.to_le_bytes()); // length = 20
        data.extend_from_slice(b"very long string");
        
        assert!(parse_string_with_limit(&data, 10).is_err());
    }

    #[test]
    fn test_calculate_simple_checksum() {
        let data = b"test";
        let checksum = calculate_simple_checksum(data);
        assert_eq!(checksum, 't' as u32 + 'e' as u32 + 's' as u32 + 't' as u32);
    }

    #[test]
    fn test_parse_with_nesting_depth() {
        let data = b"test";
        let parser = |input: &[u8]| take(4usize)(input);
        
        let (remaining, result) = parse_with_nesting_depth(&data, parser, 5, 0).unwrap();
        assert_eq!(remaining.len(), 0);
        assert_eq!(result, b"test");
    }

    #[test]
    fn test_parse_with_nesting_depth_overflow() {
        let data = b"test";
        let parser = |input: &[u8]| take(4usize)(input);
        
        assert!(parse_with_nesting_depth(&data, parser, 5, 10).is_err());
    }

    #[test]
    fn test_parse_options() {
        let options = ParseOptions::new()
            .ignore_crc_errors(true)
            .max_nesting_depth(10);
        
        assert!(options.ignore_crc_errors);
        assert_eq!(options.max_nesting_depth, 10);
    }
}
