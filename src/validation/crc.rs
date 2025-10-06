//! Валидация CRC

use crate::error::{crc::CrcError, Result};
use crc::{Crc, CRC_32_ISO_HDLC};

/// Валидатор CRC
pub struct CrcValidator {
    crc32: Crc<u32>,
}

impl CrcValidator {
    /// Создать новый валидатор CRC
    pub fn new() -> Self {
        Self {
            crc32: Crc::<u32>::new(&CRC_32_ISO_HDLC),
        }
    }

    /// Вычислить CRC-32 для данных
    pub fn calculate_crc32(&self, data: &[u8]) -> u32 {
        self.crc32.checksum(data)
    }

    /// Вычислить CRC-32C для данных
    pub fn calculate_crc32c(&self, data: &[u8]) -> u32 {
        // Используем CRC-32C (Castagnoli)
        let mut crc = 0xFFFFFFFFu32;
        
        for &byte in data {
            crc ^= byte as u32;
            for _ in 0..8 {
                if crc & 1 != 0 {
                    crc = (crc >> 1) ^ 0x82F63B78;
                } else {
                    crc >>= 1;
                }
            }
        }
        
        !crc
    }

    /// Вычислить CRC-16 для данных
    pub fn calculate_crc16(&self, data: &[u8]) -> u16 {
        let mut crc = 0xFFFFu16;
        
        for &byte in data {
            crc ^= byte as u16;
            for _ in 0..8 {
                if crc & 1 != 0 {
                    crc = (crc >> 1) ^ 0xA001;
                } else {
                    crc >>= 1;
                }
            }
        }
        
        crc
    }

    /// Проверить CRC-32
    pub fn validate_crc32(&self, data: &[u8], expected: u32) -> Result<()> {
        let actual = self.calculate_crc32(data);
        if actual != expected {
            return Err(CrcError::mismatch(expected, actual).into());
        }
        Ok(())
    }

    /// Проверить CRC-32C
    pub fn validate_crc32c(&self, data: &[u8], expected: u32) -> Result<()> {
        let actual = self.calculate_crc32c(data);
        if actual != expected {
            return Err(CrcError::mismatch(expected, actual).into());
        }
        Ok(())
    }

    /// Проверить CRC-16
    pub fn validate_crc16(&self, data: &[u8], expected: u16) -> Result<()> {
        let actual = self.calculate_crc16(data);
        if actual != expected {
            return Err(CrcError::mismatch(expected as u32, actual as u32).into());
        }
        Ok(())
    }

    /// Универсальная проверка CRC
    pub fn validate(&self, data: &[u8], expected_crc: u32) -> Result<()> {
        // По умолчанию используем CRC-32
        self.validate_crc32(data, expected_crc)
    }

    /// Проверить CRC с указанием алгоритма
    pub fn validate_with_algorithm(
        &self,
        data: &[u8],
        expected_crc: u32,
        algorithm: CrcAlgorithm,
    ) -> Result<()> {
        match algorithm {
            CrcAlgorithm::Crc32 => self.validate_crc32(data, expected_crc),
            CrcAlgorithm::Crc32C => self.validate_crc32c(data, expected_crc),
            CrcAlgorithm::Crc16 => self.validate_crc16(data, expected_crc as u16),
            CrcAlgorithm::Crc8 => {
                let actual = self.calculate_crc8(data);
                let expected = expected_crc as u8;
                if actual != expected {
                    return Err(CrcError::mismatch(expected as u32, actual as u32).into());
                }
                Ok(())
            }
            CrcAlgorithm::Crc64 => {
                let actual = self.calculate_crc64(data);
                let expected = expected_crc as u64;
                if actual != expected {
                    return Err(CrcError::mismatch(expected as u32, actual as u32).into());
                }
                Ok(())
            }
            CrcAlgorithm::Custom(_) => {
                Err(CrcError::unsupported_algorithm("пользовательский алгоритм".to_string()).into())
            }
        }
    }

    /// Вычислить CRC-8
    fn calculate_crc8(&self, data: &[u8]) -> u8 {
        let mut crc = 0x00u8;
        
        for &byte in data {
            crc ^= byte;
            for _ in 0..8 {
                if crc & 0x80 != 0 {
                    crc = (crc << 1) ^ 0x07;
                } else {
                    crc <<= 1;
                }
            }
        }
        
        crc
    }

    /// Вычислить CRC-64
    fn calculate_crc64(&self, data: &[u8]) -> u64 {
        let mut crc = 0x0000000000000000u64;
        let polynomial = 0x42F0E1EBA9EA3693u64;
        
        for &byte in data {
            crc ^= byte as u64;
            for _ in 0..8 {
                if crc & 1 != 0 {
                    crc = (crc >> 1) ^ polynomial;
                } else {
                    crc >>= 1;
                }
            }
        }
        
        !crc
    }

    /// Проверить CRC для части данных
    pub fn validate_partial(
        &self,
        data: &[u8],
        start: usize,
        end: usize,
        expected_crc: u32,
    ) -> Result<()> {
        if start >= end || end > data.len() {
            return Err(CrcError::computation_error(
                "Некорректные границы для частичной проверки CRC".to_string(),
            ).into());
        }

        let slice = &data[start..end];
        self.validate(slice, expected_crc)
    }

    /// Проверить CRC для нескольких блоков
    pub fn validate_blocks(
        &self,
        blocks: &[&[u8]],
        expected_crc: u32,
    ) -> Result<()> {
        let mut combined = Vec::new();
        for block in blocks {
            combined.extend_from_slice(block);
        }
        
        self.validate(&combined, expected_crc)
    }
}

impl Default for CrcValidator {
    fn default() -> Self {
        Self::new()
    }
}

/// Алгоритмы CRC (повторное определение для использования в модуле)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CrcAlgorithm {
    /// CRC-32
    Crc32,
    /// CRC-32C (Castagnoli)
    Crc32C,
    /// CRC-16
    Crc16,
    /// CRC-8
    Crc8,
    /// CRC-64
    Crc64,
    /// Пользовательский алгоритм
    Custom(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_crc32_calculation() {
        let validator = CrcValidator::new();
        let data = b"Hello, World!";
        let crc = validator.calculate_crc32(data);
        
        // Проверяем, что CRC вычисляется корректно
        assert_ne!(crc, 0);
    }

    #[test]
    fn test_crc32_validation() {
        let validator = CrcValidator::new();
        let data = b"Hello, World!";
        let crc = validator.calculate_crc32(data);
        
        // Проверяем, что валидация проходит для правильного CRC
        assert!(validator.validate_crc32(data, crc).is_ok());
        
        // Проверяем, что валидация не проходит для неправильного CRC
        assert!(validator.validate_crc32(data, crc + 1).is_err());
    }

    #[test]
    fn test_crc32c_calculation() {
        let validator = CrcValidator::new();
        let data = b"Hello, World!";
        let crc = validator.calculate_crc32c(data);
        
        assert_ne!(crc, 0);
    }

    #[test]
    fn test_crc16_calculation() {
        let validator = CrcValidator::new();
        let data = b"Hello, World!";
        let crc = validator.calculate_crc16(data);
        
        assert_ne!(crc, 0);
    }

    #[test]
    fn test_partial_validation() {
        let validator = CrcValidator::new();
        let data = b"Hello, World!";
        let full_crc = validator.calculate_crc32(data);
        
        // Проверяем частичную валидацию
        assert!(validator.validate_partial(data, 0, data.len(), full_crc).is_ok());
        
        // Проверяем валидацию части данных
        let partial_crc = validator.calculate_crc32(&data[0..5]);
        assert!(validator.validate_partial(data, 0, 5, partial_crc).is_ok());
    }

    #[test]
    fn test_blocks_validation() {
        let validator = CrcValidator::new();
        let block1 = b"Hello";
        let block2 = b", World!";
        let combined = [block1, block2].concat();
        let expected_crc = validator.calculate_crc32(&combined);
        
        assert!(validator.validate_blocks(&[block1, block2], expected_crc).is_ok());
    }
}
