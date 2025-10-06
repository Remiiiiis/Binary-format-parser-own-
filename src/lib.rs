//! Парсер бинарного формата (own)
//! 
//! Высокопроизводительный парсер собственного бинарного формата с поддержкой
//! проверки CRC и надежной обработкой ошибок.

#![warn(missing_docs)]
#![warn(clippy::all)]
#![warn(clippy::pedantic)]

pub mod error;
pub mod format;
pub mod parser;
pub mod validation;
pub mod utils;

use crate::error::ParserError;
use crate::format::{Header, Metadata, ParseResult};
use crate::parser::Parser as InternalParser;
use crate::validation::ValidationLevel;

/// Основной парсер бинарного формата
pub struct Parser {
    internal: InternalParser,
}

/// Конфигурация парсера
#[derive(Debug, Clone)]
pub struct ParserConfig {
    /// Уровень валидации
    pub validation_level: ValidationLevel,
    /// Включить проверку CRC
    pub crc_validation: bool,
    /// Разрешить частичный парсинг
    pub allow_partial_parsing: bool,
    /// Максимальный размер файла (в байтах)
    pub max_file_size: usize,
}

impl Default for ParserConfig {
    fn default() -> Self {
        Self {
            validation_level: ValidationLevel::Standard,
            crc_validation: true,
            allow_partial_parsing: false,
            max_file_size: 100 * 1024 * 1024, // 100 MB
        }
    }
}

impl ParserConfig {
    /// Создать новый экземпляр конфигурации
    pub fn new() -> Self {
        Self::default()
    }

    /// Создать builder для конфигурации
    pub fn builder() -> ParserConfigBuilder {
        ParserConfigBuilder::new()
    }
}

/// Builder для конфигурации парсера
pub struct ParserConfigBuilder {
    config: ParserConfig,
}

impl ParserConfigBuilder {
    fn new() -> Self {
        Self {
            config: ParserConfig::default(),
        }
    }

    /// Установить уровень валидации
    pub fn validation_level(mut self, level: ValidationLevel) -> Self {
        self.config.validation_level = level;
        self
    }

    /// Включить/выключить проверку CRC
    pub fn crc_validation(mut self, enabled: bool) -> Self {
        self.config.crc_validation = enabled;
        self
    }

    /// Разрешить частичный парсинг
    pub fn allow_partial_parsing(mut self, allowed: bool) -> Self {
        self.config.allow_partial_parsing = allowed;
        self
    }

    /// Установить максимальный размер файла
    pub fn max_file_size(mut self, size: usize) -> Self {
        self.config.max_file_size = size;
        self
    }

    /// Построить конфигурацию
    pub fn build(self) -> ParserConfig {
        self.config
    }
}

impl Parser {
    /// Создать новый парсер с конфигурацией по умолчанию
    pub fn new(config: ParserConfig) -> Self {
        Self {
            internal: InternalParser::new(config),
        }
    }

    /// Парсинг бинарных данных
    pub fn parse(&self, data: &[u8]) -> Result<ParseResult, ParserError> {
        self.internal.parse(data)
    }

    /// Парсинг с кастомными опциями
    pub fn parse_with_options(
        &self,
        data: &[u8],
        options: ParseOptions,
    ) -> Result<ParseResult, ParserError> {
        self.internal.parse_with_options(data, options)
    }
}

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

// Re-экспорт основных типов
pub use error::ParserError;
pub use format::{Header, Metadata, ParseResult};
pub use validation::ValidationLevel;
