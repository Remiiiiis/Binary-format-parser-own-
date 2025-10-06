//! Модуль ошибок для парсера бинарного формата
//! 
//! Содержит иерархию ошибок с подробной информацией о причинах неудач.

pub mod parser;
pub mod validation;
pub mod crc;

use std::fmt;

/// Основной тип ошибки парсера
#[derive(thiserror::Error, Debug)]
pub enum ParserError {
    /// Ошибки парсинга
    #[error("Ошибка парсинга: {0}")]
    Parsing(#[from] parser::ParsingError),
    
    /// Ошибки валидации
    #[error("Ошибка валидации: {0}")]
    Validation(#[from] validation::ValidationError),
    
    /// Ошибки CRC
    #[error("Ошибка CRC: {0}")]
    Crc(#[from] crc::CrcError),
    
    /// Ошибки ввода/вывода
    #[error("IO ошибка: {0}")]
    Io(#[from] std::io::Error),
    
    /// Неожиданный конец данных
    #[error("Неожиданный конец данных на позиции {position}")]
    UnexpectedEof { position: usize },
    
    /// Некорректная версия формата
    #[error("Неподдерживаемая версия формата: {version}")]
    UnsupportedVersion { version: u32 },
    
    /// Превышен максимальный размер
    #[error("Размер данных ({size} байт) превышает максимально допустимый ({max_size} байт)")]
    SizeExceeded { size: usize, max_size: usize },
    
    /// Некорректная конфигурация
    #[error("Некорректная конфигурация: {reason}")]
    InvalidConfig { reason: String },
}

impl ParserError {
    /// Получить позицию ошибки, если доступна
    pub fn position(&self) -> Option<usize> {
        match self {
            ParserError::Parsing(e) => e.position(),
            ParserError::Validation(e) => e.position(),
            ParserError::UnexpectedEof { position } => Some(*position),
            _ => None,
        }
    }

    /// Проверить, является ли ошибка критической
    pub fn is_critical(&self) -> bool {
        match self {
            ParserError::Parsing(_) => true,
            ParserError::Validation(_) => true,
            ParserError::UnexpectedEof { .. } => true,
            ParserError::UnsupportedVersion { .. } => true,
            ParserError::SizeExceeded { .. } => true,
            ParserError::InvalidConfig { .. } => true,
            ParserError::Crc(e) => !e.is_recoverable(),
            ParserError::Io(_) => true,
        }
    }

    /// Получить код ошибки
    pub fn error_code(&self) -> ErrorCode {
        match self {
            ParserError::Parsing(_) => ErrorCode::ParsingFailed,
            ParserError::Validation(_) => ErrorCode::ValidationFailed,
            ParserError::Crc(_) => ErrorCode::CrcMismatch,
            ParserError::Io(_) => ErrorCode::IoError,
            ParserError::UnexpectedEof { .. } => ErrorCode::UnexpectedEof,
            ParserError::UnsupportedVersion { .. } => ErrorCode::UnsupportedVersion,
            ParserError::SizeExceeded { .. } => ErrorCode::SizeExceeded,
            ParserError::InvalidConfig { .. } => ErrorCode::InvalidConfig,
        }
    }
}

/// Коды ошибок для программной обработки
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum ErrorCode {
    /// Ошибка парсинга
    ParsingFailed = 1001,
    /// Ошибка валидации
    ValidationFailed = 1002,
    /// Несоответствие CRC
    CrcMismatch = 1003,
    /// IO ошибка
    IoError = 1004,
    /// Неожиданный конец данных
    UnexpectedEof = 1005,
    /// Неподдерживаемая версия
    UnsupportedVersion = 1006,
    /// Превышен размер
    SizeExceeded = 1007,
    /// Некорректная конфигурация
    InvalidConfig = 1008,
}

impl fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "E{:04}", *self as u32)
    }
}

/// Результат операции с возможностью детализированной ошибки
pub type Result<T> = std::result::Result<T, ParserError>;

/// Макрос для создания ошибок с контекстом
#[macro_export]
macro_rules! parse_error {
    ($kind:expr, $msg:expr) => {
        $crate::error::parser::ParsingError::new($kind, $msg)
    };
    ($kind:expr, $msg:expr, $pos:expr) => {
        $crate::error::parser::ParsingError::with_position($kind, $msg, $pos)
    };
}

/// Макрос для создания ошибок валидации
#[macro_export]
macro_rules! validation_error {
    ($kind:expr, $msg:expr) => {
        $crate::error::validation::ValidationError::new($kind, $msg)
    };
    ($kind:expr, $msg:expr, $pos:expr) => {
        $crate::error::validation::ValidationError::with_position($kind, $msg, $pos)
    };
}

/// Макрос для создания ошибок CRC
#[macro_export]
macro_rules! crc_error {
    ($expected:expr, $actual:expr) => {
        $crate::error::crc::CrcError::mismatch($expected, $actual)
    };
    ($expected:expr, $actual:expr, $pos:expr) => {
        $crate::error::crc::CrcError::mismatch_at($expected, $actual, $pos)
    };
}
