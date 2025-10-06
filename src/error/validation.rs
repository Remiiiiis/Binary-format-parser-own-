//! Ошибки валидации

use std::fmt;

/// Ошибки валидации данных
#[derive(thiserror::Error, Debug)]
pub enum ValidationError {
    /// Ошибка валидации формата
    #[error("Ошибка валидации формата на позиции {position}: {message}")]
    FormatError { position: usize, message: String },
    
    /// Ошибка валидации целостности
    #[error("Ошибка валидации целостности: {message}")]
    IntegrityError { message: String },
    
    /// Некорректная версия
    #[error("Некорректная версия {version}, поддерживаются версии {supported_range}")]
    InvalidVersion { 
        version: u32, 
        supported_range: String 
    },
    
    /// Некорректная сигнатура
    #[error("Некорректная сигнатура '{signature}' на позиции {position}, ожидалась '{expected}'")]
    InvalidSignature { 
        signature: String, 
        expected: String, 
        position: usize 
    },
    
    /// Некорректные флаги
    #[error("Некорректные флаги {flags:08x} на позиции {position}: {message}")]
    InvalidFlags { 
        flags: u32, 
        position: usize, 
        message: String 
    },
    
    /// Некорректная структура данных
    #[error("Некорректная структура данных на позиции {position}: {message}")]
    InvalidStructure { position: usize, message: String },
    
    /// Некорректные ограничения
    #[error("Нарушены ограничения: {constraint}")]
    ConstraintViolation { constraint: String },
    
    /// Ошибка валидации зависимостей
    #[error("Ошибка валидации зависимостей: {message}")]
    DependencyError { message: String },
    
    /// Ошибка валидации метаданных
    #[error("Ошибка валидации метаданных на позиции {position}: {message}")]
    MetadataError { position: usize, message: String },
}

impl ValidationError {
    /// Создать новую ошибку валидации
    pub fn new(kind: ValidationErrorKind, message: String) -> Self {
        match kind {
            ValidationErrorKind::FormatError => Self::FormatError { 
                position: 0, 
                message 
            },
            ValidationErrorKind::IntegrityError => Self::IntegrityError { message },
            ValidationErrorKind::MetadataError => Self::MetadataError { 
                position: 0, 
                message 
            },
        }
    }

    /// Создать ошибку с позицией
    pub fn with_position(
        kind: ValidationErrorKind, 
        message: String, 
        position: usize
    ) -> Self {
        match kind {
            ValidationErrorKind::FormatError => Self::FormatError { 
                position, 
                message 
            },
            ValidationErrorKind::IntegrityError => Self::IntegrityError { message },
            ValidationErrorKind::MetadataError => Self::MetadataError { 
                position, 
                message 
            },
        }
    }

    /// Получить позицию ошибки
    pub fn position(&self) -> Option<usize> {
        match self {
            Self::FormatError { position, .. } => Some(*position),
            Self::IntegrityError { .. } => None,
            Self::InvalidVersion { .. } => None,
            Self::InvalidSignature { position, .. } => Some(*position),
            Self::InvalidFlags { position, .. } => Some(*position),
            Self::InvalidStructure { position, .. } => Some(*position),
            Self::ConstraintViolation { .. } => None,
            Self::DependencyError { .. } => None,
            Self::MetadataError { position, .. } => Some(*position),
        }
    }

    /// Проверить, является ли ошибка критической
    pub fn is_critical(&self) -> bool {
        match self {
            Self::InvalidVersion { .. } => true,
            Self::InvalidSignature { .. } => true,
            Self::IntegrityError { .. } => true,
            _ => false,
        }
    }

    /// Получить категорию ошибки
    pub fn category(&self) -> ValidationErrorCategory {
        match self {
            Self::FormatError { .. } => ValidationErrorCategory::Format,
            Self::IntegrityError { .. } => ValidationErrorCategory::Integrity,
            Self::InvalidVersion { .. } => ValidationErrorCategory::Version,
            Self::InvalidSignature { .. } => ValidationErrorCategory::Format,
            Self::InvalidFlags { .. } => ValidationErrorCategory::Format,
            Self::InvalidStructure { .. } => ValidationErrorCategory::Structure,
            Self::ConstraintViolation { .. } => ValidationErrorCategory::Constraint,
            Self::DependencyError { .. } => ValidationErrorCategory::Dependency,
            Self::MetadataError { .. } => ValidationErrorCategory::Metadata,
        }
    }
}

/// Категории ошибок валидации
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValidationErrorCategory {
    /// Ошибки формата
    Format,
    /// Ошибки целостности
    Integrity,
    /// Ошибки версии
    Version,
    /// Ошибки структуры
    Structure,
    /// Нарушения ограничений
    Constraint,
    /// Ошибки зависимостей
    Dependency,
    /// Ошибки метаданных
    Metadata,
}

impl fmt::Display for ValidationErrorCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ValidationErrorCategory::Format => write!(f, "формат"),
            ValidationErrorCategory::Integrity => write!(f, "целостность"),
            ValidationErrorCategory::Version => write!(f, "версия"),
            ValidationErrorCategory::Structure => write!(f, "структура"),
            ValidationErrorCategory::Constraint => write!(f, "ограничения"),
            ValidationErrorCategory::Dependency => write!(f, "зависимости"),
            ValidationErrorCategory::Metadata => write!(f, "метаданные"),
        }
    }
}

/// Категории ошибок валидации для создания
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValidationErrorKind {
    /// Ошибка валидации формата
    FormatError,
    /// Ошибка валидации целостности
    IntegrityError,
    /// Ошибка валидации метаданных
    MetadataError,
}

impl fmt::Display for ValidationErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ValidationErrorKind::FormatError => write!(f, "ошибка формата"),
            ValidationErrorKind::IntegrityError => write!(f, "ошибка целостности"),
            ValidationErrorKind::MetadataError => write!(f, "ошибка метаданных"),
        }
    }
}
