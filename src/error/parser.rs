//! Ошибки парсинга

use std::fmt;

/// Ошибки, возникающие во время парсинга
#[derive(thiserror::Error, Debug)]
pub enum ParsingError {
    /// Некорректный заголовок
    #[error("Некорректный заголовок на позиции {position}: {message}")]
    InvalidHeader { position: usize, message: String },
    
    /// Некорректные метаданные
    #[error("Некорректные метаданные на позиции {position}: {message}")]
    InvalidMetadata { position: usize, message: String },
    
    /// Некорректные данные
    #[error("Некорректные данные на позиции {position}: {message}")]
    InvalidData { position: usize, message: String },
    
    /// Неожиданный тег
    #[error("Неожиданный тег '{tag}' на позиции {position}, ожидался '{expected}'")]
    UnexpectedTag { 
        tag: String, 
        expected: String, 
        position: usize 
    },
    
    /// Некорректная длина
    #[error("Некорректная длина {length} на позиции {position}, ожидалась {expected}")]
    InvalidLength { 
        length: usize, 
        expected: usize, 
        position: usize 
    },
    
    /// Некорректный тип данных
    #[error("Некорректный тип данных '{type_name}' на позиции {position}")]
    InvalidDataType { type_name: String, position: usize },
    
    /// Ошибка декодирования
    #[error("Ошибка декодирования на позиции {position}: {message}")]
    DecodingError { position: usize, message: String },
    
    /// Недостаточно данных
    #[error("Недостаточно данных: требуется {required} байт, доступно {available}")]
    InsufficientData { required: usize, available: usize },
    
    /// Переполнение стека парсера
    #[error("Переполнение стека парсера на глубине {depth}")]
    ParserStackOverflow { depth: usize },
    
    /// Ошибка nom парсера
    #[error("Ошибка nom парсера: {kind}")]
    NomError { kind: NomErrorKind },
}

/// Типы ошибок nom
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NomErrorKind {
    /// Недостаточно данных
    Incomplete,
    /// Некорректный символ
    Tag,
    /// Некорректная длина
    Length,
    /// Некорректное значение
    Value,
    /// Ошибка контекста
    Context,
    /// Другие ошибки
    Other(String),
}

impl fmt::Display for NomErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NomErrorKind::Incomplete => write!(f, "недостаточно данных"),
            NomErrorKind::Tag => write!(f, "некорректный тег"),
            NomErrorKind::Length => write!(f, "некорректная длина"),
            NomErrorKind::Value => write!(f, "некорректное значение"),
            NomErrorKind::Context => write!(f, "ошибка контекста"),
            NomErrorKind::Other(msg) => write!(f, "{}", msg),
        }
    }
}

impl ParsingError {
    /// Создать новую ошибку парсинга
    pub fn new(kind: ParsingErrorKind, message: String) -> Self {
        match kind {
            ParsingErrorKind::InvalidHeader => Self::InvalidHeader { 
                position: 0, 
                message 
            },
            ParsingErrorKind::InvalidMetadata => Self::InvalidMetadata { 
                position: 0, 
                message 
            },
            ParsingErrorKind::InvalidData => Self::InvalidData { 
                position: 0, 
                message 
            },
            ParsingErrorKind::DecodingError => Self::DecodingError { 
                position: 0, 
                message 
            },
        }
    }

    /// Создать ошибку с позицией
    pub fn with_position(
        kind: ParsingErrorKind, 
        message: String, 
        position: usize
    ) -> Self {
        match kind {
            ParsingErrorKind::InvalidHeader => Self::InvalidHeader { 
                position, 
                message 
            },
            ParsingErrorKind::InvalidMetadata => Self::InvalidMetadata { 
                position, 
                message 
            },
            ParsingErrorKind::InvalidData => Self::InvalidData { 
                position, 
                message 
            },
            ParsingErrorKind::DecodingError => Self::DecodingError { 
                position, 
                message 
            },
        }
    }

    /// Получить позицию ошибки
    pub fn position(&self) -> Option<usize> {
        match self {
            Self::InvalidHeader { position, .. } => Some(*position),
            Self::InvalidMetadata { position, .. } => Some(*position),
            Self::InvalidData { position, .. } => Some(*position),
            Self::UnexpectedTag { position, .. } => Some(*position),
            Self::InvalidLength { position, .. } => Some(*position),
            Self::InvalidDataType { position, .. } => Some(*position),
            Self::DecodingError { position, .. } => Some(*position),
            Self::InsufficientData { .. } => None,
            Self::ParserStackOverflow { .. } => None,
            Self::NomError { .. } => None,
        }
    }

    /// Проверить, является ли ошибка критической
    pub fn is_critical(&self) -> bool {
        match self {
            Self::InvalidHeader { .. } => true,
            Self::ParserStackOverflow { .. } => true,
            _ => false,
        }
    }
}

/// Категории ошибок парсинга
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParsingErrorKind {
    /// Некорректный заголовок
    InvalidHeader,
    /// Некорректные метаданные
    InvalidMetadata,
    /// Некорректные данные
    InvalidData,
    /// Ошибка декодирования
    DecodingError,
}

impl fmt::Display for ParsingErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParsingErrorKind::InvalidHeader => write!(f, "некорректный заголовок"),
            ParsingErrorKind::InvalidMetadata => write!(f, "некорректные метаданные"),
            ParsingErrorKind::InvalidData => write!(f, "некорректные данные"),
            ParsingErrorKind::DecodingError => write!(f, "ошибка декодирования"),
        }
    }
}

/// Конвертация из nom::Err для интеграции с nom
impl From<nom::Err<nom::error::Error<&[u8]>>> for ParsingError {
    fn from(err: nom::Err<nom::error::Error<&[u8]>>) -> Self {
        match err {
            nom::Err::Incomplete(_) => Self::NomError { 
                kind: NomErrorKind::Incomplete 
            },
            nom::Err::Error(e) | nom::Err::Failure(e) => {
                let kind = match e.code {
                    nom::error::ErrorKind::Tag => NomErrorKind::Tag,
                    nom::error::ErrorKind::LengthValue => NomErrorKind::Length,
                    nom::error::ErrorKind::Value => NomErrorKind::Value,
                    nom::error::ErrorKind::Context => NomErrorKind::Context,
                    _ => NomErrorKind::Other(format!("{:?}", e.code)),
                };
                Self::NomError { kind }
            }
        }
    }
}
