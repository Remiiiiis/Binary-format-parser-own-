//! Ошибки CRC

use std::fmt;

/// Ошибки проверки CRC
#[derive(thiserror::Error, Debug)]
pub enum CrcError {
    /// Несоответствие CRC
    #[error("Несоответствие CRC: ожидался 0x{expected:08x}, получен 0x{actual:08x} на позиции {position}")]
    Mismatch { 
        expected: u32, 
        actual: u32, 
        position: usize 
    },
    
    /// Несоответствие CRC без позиции
    #[error("Несоответствие CRC: ожидался 0x{expected:08x}, получен 0x{actual:08x}")]
    MismatchNoPosition { 
        expected: u32, 
        actual: u32 
    },
    
    /// Ошибка вычисления CRC
    #[error("Ошибка вычисления CRC: {message}")]
    ComputationError { message: String },
    
    /// Неподдерживаемый алгоритм CRC
    #[error("Неподдерживаемый алгоритм CRC: {algorithm}")]
    UnsupportedAlgorithm { algorithm: String },
    
    /// Ошибка инициализации CRC
    #[error("Ошибка инициализации CRC: {message}")]
    InitializationError { message: String },
    
    /// Ошибка финализации CRC
    #[error("Ошибка финализации CRC: {message}")]
    FinalizationError { message: String },
    
    /// Недостаточно данных для CRC
    #[error("Недостаточно данных для вычисления CRC: требуется {required} байт, доступно {available}")]
    InsufficientData { required: usize, available: usize },
    
    /// Множественные ошибки CRC
    #[error("Множественные ошибки CRC: {count} ошибок")]
    MultipleErrors { count: usize },
}

impl CrcError {
    /// Создать ошибку несоответствия CRC
    pub fn mismatch(expected: u32, actual: u32) -> Self {
        Self::MismatchNoPosition { expected, actual }
    }

    /// Создать ошибку несоответствия CRC с позицией
    pub fn mismatch_at(expected: u32, actual: u32, position: usize) -> Self {
        Self::Mismatch { expected, actual, position }
    }

    /// Создать ошибку вычисления CRC
    pub fn computation_error(message: String) -> Self {
        Self::ComputationError { message }
    }

    /// Создать ошибку неподдерживаемого алгоритма
    pub fn unsupported_algorithm(algorithm: String) -> Self {
        Self::UnsupportedAlgorithm { algorithm }
    }

    /// Получить позицию ошибки
    pub fn position(&self) -> Option<usize> {
        match self {
            Self::Mismatch { position, .. } => Some(*position),
            _ => None,
        }
    }

    /// Проверить, является ли ошибка критической
    pub fn is_critical(&self) -> bool {
        match self {
            Self::Mismatch { .. } => true,
            Self::MismatchNoPosition { .. } => true,
            Self::MultipleErrors { .. } => true,
            _ => false,
        }
    }

    /// Проверить, можно ли восстановиться от ошибки
    pub fn is_recoverable(&self) -> bool {
        match self {
            Self::Mismatch { .. } => false,
            Self::MismatchNoPosition { .. } => false,
            Self::MultipleErrors { .. } => false,
            _ => true,
        }
    }

    /// Получить ожидаемое значение CRC
    pub fn expected_crc(&self) -> Option<u32> {
        match self {
            Self::Mismatch { expected, .. } => Some(*expected),
            Self::MismatchNoPosition { expected, .. } => Some(*expected),
            _ => None,
        }
    }

    /// Получить фактическое значение CRC
    pub fn actual_crc(&self) -> Option<u32> {
        match self {
            Self::Mismatch { actual, .. } => Some(*actual),
            Self::MismatchNoPosition { actual, .. } => Some(*actual),
            _ => None,
        }
    }

    /// Получить категорию ошибки
    pub fn category(&self) -> CrcErrorCategory {
        match self {
            Self::Mismatch { .. } | Self::MismatchNoPosition { .. } => {
                CrcErrorCategory::Validation
            }
            Self::ComputationError { .. } => CrcErrorCategory::Computation,
            Self::UnsupportedAlgorithm { .. } => CrcErrorCategory::Algorithm,
            Self::InitializationError { .. } | Self::FinalizationError { .. } => {
                CrcErrorCategory::Initialization
            }
            Self::InsufficientData { .. } => CrcErrorCategory::Data,
            Self::MultipleErrors { .. } => CrcErrorCategory::Validation,
        }
    }
}

/// Категории ошибок CRC
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CrcErrorCategory {
    /// Ошибки валидации
    Validation,
    /// Ошибки вычисления
    Computation,
    /// Ошибки алгоритма
    Algorithm,
    /// Ошибки инициализации
    Initialization,
    /// Ошибки данных
    Data,
}

impl fmt::Display for CrcErrorCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CrcErrorCategory::Validation => write!(f, "валидация"),
            CrcErrorCategory::Computation => write!(f, "вычисление"),
            CrcErrorCategory::Algorithm => write!(f, "алгоритм"),
            CrcErrorCategory::Initialization => write!(f, "инициализация"),
            CrcErrorCategory::Data => write!(f, "данные"),
        }
    }
}

/// Алгоритмы CRC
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

impl fmt::Display for CrcAlgorithm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CrcAlgorithm::Crc32 => write!(f, "CRC-32"),
            CrcAlgorithm::Crc32C => write!(f, "CRC-32C"),
            CrcAlgorithm::Crc16 => write!(f, "CRC-16"),
            CrcAlgorithm::Crc8 => write!(f, "CRC-8"),
            CrcAlgorithm::Crc64 => write!(f, "CRC-64"),
            CrcAlgorithm::Custom(name) => write!(f, "{}", name),
        }
    }
}

/// Конфигурация CRC
#[derive(Debug, Clone)]
pub struct CrcConfig {
    /// Алгоритм CRC
    pub algorithm: CrcAlgorithm,
    /// Полином
    pub polynomial: u64,
    /// Начальное значение
    pub initial_value: u64,
    /// Значение для XOR финализации
    pub final_xor: u64,
    /// Обратный порядок битов
    pub reflect_input: bool,
    /// Обратный порядок выходных битов
    pub reflect_output: bool,
}

impl Default for CrcConfig {
    fn default() -> Self {
        Self {
            algorithm: CrcAlgorithm::Crc32,
            polynomial: 0x04C11DB7,
            initial_value: 0xFFFFFFFF,
            final_xor: 0xFFFFFFFF,
            reflect_input: true,
            reflect_output: true,
        }
    }
}

impl CrcConfig {
    /// Создать конфигурацию для CRC-32
    pub fn crc32() -> Self {
        Self {
            algorithm: CrcAlgorithm::Crc32,
            polynomial: 0x04C11DB7,
            initial_value: 0xFFFFFFFF,
            final_xor: 0xFFFFFFFF,
            reflect_input: true,
            reflect_output: true,
        }
    }

    /// Создать конфигурацию для CRC-32C
    pub fn crc32c() -> Self {
        Self {
            algorithm: CrcAlgorithm::Crc32C,
            polynomial: 0x1EDC6F41,
            initial_value: 0xFFFFFFFF,
            final_xor: 0xFFFFFFFF,
            reflect_input: true,
            reflect_output: true,
        }
    }

    /// Создать конфигурацию для CRC-16
    pub fn crc16() -> Self {
        Self {
            algorithm: CrcAlgorithm::Crc16,
            polynomial: 0x8005,
            initial_value: 0x0000,
            final_xor: 0x0000,
            reflect_input: true,
            reflect_output: true,
        }
    }
}
