//! Валидация формата

use crate::error::{validation::ValidationError, Result};
use crate::format::Header;

/// Валидатор формата
pub struct FormatValidator {
    /// Поддерживаемые версии формата
    supported_versions: Vec<u32>,
    /// Максимальный размер заголовка
    max_header_size: usize,
    /// Максимальный размер метаданных
    max_metadata_size: usize,
}

impl FormatValidator {
    /// Создать новый валидатор формата
    pub fn new() -> Self {
        Self {
            supported_versions: vec![1, 2, 3],
            max_header_size: 1024,
            max_metadata_size: 4096,
        }
    }

    /// Валидация заголовка
    pub fn validate_header(&self, data: &[u8]) -> Result<()> {
        if data.is_empty() {
            return Err(ValidationError::FormatError {
                position: 0,
                message: "Заголовок не может быть пустым".to_string(),
            }.into());
        }

        if data.len() < 16 {
            return Err(ValidationError::FormatError {
                position: 0,
                message: "Заголовок слишком короткий (минимум 16 байт)".to_string(),
            }.into());
        }

        if data.len() > self.max_header_size {
            return Err(ValidationError::FormatError {
                position: 0,
                message: format!(
                    "Заголовок слишком длинный (максимум {} байт)",
                    self.max_header_size
                ),
            }.into());
        }

        // Проверяем сигнатуру
        self.validate_signature(data)?;

        // Проверяем версию
        self.validate_version(data)?;

        // Проверяем флаги
        self.validate_flags(data)?;

        Ok(())
    }

    /// Валидация метаданных
    pub fn validate_metadata(&self, data: &[u8]) -> Result<()> {
        if data.len() > self.max_metadata_size {
            return Err(ValidationError::MetadataError {
                position: 0,
                message: format!(
                    "Метаданные слишком длинные (максимум {} байт)",
                    self.max_metadata_size
                ),
            }.into());
        }

        // Проверяем структуру метаданных
        self.validate_metadata_structure(data)?;

        Ok(())
    }

    /// Валидация данных
    pub fn validate_data(&self, data: &[u8]) -> Result<()> {
        if data.is_empty() {
            return Err(ValidationError::FormatError {
                position: 0,
                message: "Данные не могут быть пустыми".to_string(),
            }.into());
        }

        // Проверяем базовую структуру данных
        self.validate_data_structure(data)?;

        Ok(())
    }

    /// Проверка сигнатуры
    fn validate_signature(&self, data: &[u8]) -> Result<()> {
        if data.len() < 4 {
            return Err(ValidationError::InvalidSignature {
                signature: "".to_string(),
                expected: "BFMT".to_string(),
                position: 0,
            }.into());
        }

        let signature = String::from_utf8_lossy(&data[0..4]);
        if signature != "BFMT" {
            return Err(ValidationError::InvalidSignature {
                signature: signature.to_string(),
                expected: "BFMT".to_string(),
                position: 0,
            }.into());
        }

        Ok(())
    }

    /// Проверка версии
    fn validate_version(&self, data: &[u8]) -> Result<()> {
        if data.len() < 8 {
            return Err(ValidationError::InvalidVersion {
                version: 0,
                supported_range: self.supported_versions_range(),
            }.into());
        }

        let version = u32::from_le_bytes([data[4], data[5], data[6], data[7]]);
        if !self.supported_versions.contains(&version) {
            return Err(ValidationError::InvalidVersion {
                version,
                supported_range: self.supported_versions_range(),
            }.into());
        }

        Ok(())
    }

    /// Проверка флагов
    fn validate_flags(&self, data: &[u8]) -> Result<()> {
        if data.len() < 12 {
            return Err(ValidationError::InvalidFlags {
                flags: 0,
                position: 8,
                message: "Недостаточно данных для чтения флагов".to_string(),
            }.into());
        }

        let flags = u32::from_le_bytes([data[8], data[9], data[10], data[11]]);
        
        // Проверяем зарезервированные биты
        let reserved_bits = flags & 0xFF000000;
        if reserved_bits != 0 {
            return Err(ValidationError::InvalidFlags {
                flags,
                position: 8,
                message: format!("Зарезервированные биты установлены: 0x{:08x}", reserved_bits),
            }.into());
        }

        Ok(())
    }

    /// Проверка структуры метаданных
    fn validate_metadata_structure(&self, data: &[u8]) -> Result<()> {
        if data.is_empty() {
            return Ok(()); // Пустые метаданные допустимы
        }

        // Проверяем, что данные выровнены по 4-байтовой границе
        if data.len() % 4 != 0 {
            return Err(ValidationError::MetadataError {
                position: data.len(),
                message: "Метаданные должны быть выровнены по 4-байтовой границе".to_string(),
            }.into());
        }

        Ok(())
    }

    /// Проверка структуры данных
    fn validate_data_structure(&self, data: &[u8]) -> Result<()> {
        // Базовые проверки структуры данных
        if data.len() > 100 * 1024 * 1024 { // 100 MB
            return Err(ValidationError::ConstraintViolation {
                constraint: "Размер данных превышает 100 MB".to_string(),
            }.into());
        }

        Ok(())
    }

    /// Получить строку поддерживаемых версий
    fn supported_versions_range(&self) -> String {
        if self.supported_versions.is_empty() {
            "нет поддерживаемых версий".to_string()
        } else {
            self.supported_versions
                .iter()
                .map(|v| v.to_string())
                .collect::<Vec<_>>()
                .join(", ")
        }
    }

    /// Установить поддерживаемые версии
    pub fn set_supported_versions(&mut self, versions: Vec<u32>) {
        self.supported_versions = versions;
    }

    /// Установить максимальный размер заголовка
    pub fn set_max_header_size(&mut self, size: usize) {
        self.max_header_size = size;
    }

    /// Установить максимальный размер метаданных
    pub fn set_max_metadata_size(&mut self, size: usize) {
        self.max_metadata_size = size;
    }
}

impl Default for FormatValidator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_header_success() {
        let validator = FormatValidator::new();
        let mut data = vec![0u8; 16];
        
        // Устанавливаем правильную сигнатуру
        data[0..4].copy_from_slice(b"BFMT");
        // Устанавливаем поддерживаемую версию
        data[4..8].copy_from_slice(&1u32.to_le_bytes());
        // Флаги (все биты в нижних 24 битах)
        data[8..12].copy_from_slice(&0u32.to_le_bytes());
        
        assert!(validator.validate_header(&data).is_ok());
    }

    #[test]
    fn test_validate_header_empty() {
        let validator = FormatValidator::new();
        let data = vec![];
        
        assert!(validator.validate_header(&data).is_err());
    }

    #[test]
    fn test_validate_header_short() {
        let validator = FormatValidator::new();
        let data = vec![0u8; 8];
        
        assert!(validator.validate_header(&data).is_err());
    }

    #[test]
    fn test_validate_header_invalid_signature() {
        let validator = FormatValidator::new();
        let mut data = vec![0u8; 16];
        
        // Устанавливаем неправильную сигнатуру
        data[0..4].copy_from_slice(b"WRONG");
        data[4..8].copy_from_slice(&1u32.to_le_bytes());
        
        assert!(validator.validate_header(&data).is_err());
    }

    #[test]
    fn test_validate_header_unsupported_version() {
        let validator = FormatValidator::new();
        let mut data = vec![0u8; 16];
        
        // Устанавливаем правильную сигнатуру
        data[0..4].copy_from_slice(b"BFMT");
        // Устанавливаем неподдерживаемую версию
        data[4..8].copy_from_slice(&999u32.to_le_bytes());
        
        assert!(validator.validate_header(&data).is_err());
    }

    #[test]
    fn test_validate_metadata_success() {
        let validator = FormatValidator::new();
        let data = vec![0u8; 16]; // Выровнено по 4 байта
        
        assert!(validator.validate_metadata(&data).is_ok());
    }

    #[test]
    fn test_validate_metadata_not_aligned() {
        let validator = FormatValidator::new();
        let data = vec![0u8; 15]; // Не выровнено по 4 байта
        
        assert!(validator.validate_metadata(&data).is_err());
    }

    #[test]
    fn test_validate_data_success() {
        let validator = FormatValidator::new();
        let data = vec![0u8; 1024];
        
        assert!(validator.validate_data(&data).is_ok());
    }

    #[test]
    fn test_validate_data_empty() {
        let validator = FormatValidator::new();
        let data = vec![];
        
        assert!(validator.validate_data(&data).is_err());
    }
}
