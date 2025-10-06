//! Модуль валидации

pub mod crc;
pub mod format;
pub mod integrity;

use crate::error::{ParserError, Result};
use crate::validation::crc::CrcValidator;
use crate::validation::format::FormatValidator;
use crate::validation::integrity::IntegrityValidator;

/// Уровень валидации
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValidationLevel {
    /// Минимальная валидация
    Minimal,
    /// Стандартная валидация
    Standard,
    /// Строгая валидация
    Strict,
    /// Максимальная валидация
    Maximum,
}

impl Default for ValidationLevel {
    fn default() -> Self {
        Self::Standard
    }
}

impl ValidationLevel {
    /// Проверить, включена ли проверка CRC
    pub fn crc_enabled(&self) -> bool {
        matches!(self, Self::Standard | Self::Strict | Self::Maximum)
    }

    /// Проверить, включена ли проверка формата
    pub fn format_enabled(&self) -> bool {
        matches!(self, Self::Standard | Self::Strict | Self::Maximum)
    }

    /// Проверить, включена ли проверка целостности
    pub fn integrity_enabled(&self) -> bool {
        matches!(self, Self::Strict | Self::Maximum)
    }

    /// Проверить, включена ли расширенная валидация
    pub fn extended_enabled(&self) -> bool {
        matches!(self, Self::Maximum)
    }
}

/// Основной валидатор
pub struct Validator {
    crc: CrcValidator,
    format: FormatValidator,
    integrity: IntegrityValidator,
    level: ValidationLevel,
}

impl Validator {
    /// Создать новый валидатор
    pub fn new(level: ValidationLevel) -> Self {
        Self {
            crc: CrcValidator::new(),
            format: FormatValidator::new(),
            integrity: IntegrityValidator::new(),
            level,
        }
    }

    /// Валидация заголовка
    pub fn validate_header(&self, data: &[u8]) -> Result<()> {
        if self.level.format_enabled() {
            self.format.validate_header(data)?;
        }
        Ok(())
    }

    /// Валидация метаданных
    pub fn validate_metadata(&self, data: &[u8]) -> Result<()> {
        if self.level.format_enabled() {
            self.format.validate_metadata(data)?;
        }
        Ok(())
    }

    /// Валидация данных
    pub fn validate_data(&self, data: &[u8]) -> Result<()> {
        if self.level.format_enabled() {
            self.format.validate_data(data)?;
        }
        
        if self.level.integrity_enabled() {
            self.integrity.validate_data(data)?;
        }
        
        Ok(())
    }

    /// Проверка CRC
    pub fn validate_crc(&self, data: &[u8], expected_crc: u32) -> Result<()> {
        if self.level.crc_enabled() {
            self.crc.validate(data, expected_crc)?;
        }
        Ok(())
    }

    /// Полная валидация
    pub fn validate_all(&self, data: &[u8], expected_crc: Option<u32>) -> Result<()> {
        self.validate_header(data)?;
        self.validate_metadata(data)?;
        self.validate_data(data)?;
        
        if let Some(crc) = expected_crc {
            self.validate_crc(data, crc)?;
        }
        
        Ok(())
    }

    /// Получить уровень валидации
    pub fn level(&self) -> ValidationLevel {
        self.level
    }

    /// Установить уровень валидации
    pub fn set_level(&mut self, level: ValidationLevel) {
        self.level = level;
    }
}

impl Default for Validator {
    fn default() -> Self {
        Self::new(ValidationLevel::default())
    }
}
