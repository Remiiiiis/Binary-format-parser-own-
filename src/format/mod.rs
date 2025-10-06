//! Форматы данных

pub mod header;
pub mod metadata;
pub mod types;

use crate::error::Result;
use serde::{Deserialize, Serialize};

/// Результат парсинга
#[derive(Debug, Clone, PartialEq)]
pub struct ParseResult {
    /// Заголовок файла
    pub header: Header,
    /// Метаданные
    pub metadata: Option<Metadata>,
    /// Основные данные
    pub data: Vec<u8>,
    /// Дополнительные блоки данных
    pub additional_blocks: Vec<DataBlock>,
    /// Статистика парсинга
    pub stats: ParseStats,
}

impl ParseResult {
    /// Создать новый результат парсинга
    pub fn new(header: Header) -> Self {
        Self {
            header,
            metadata: None,
            data: Vec::new(),
            additional_blocks: Vec::new(),
            stats: ParseStats::default(),
        }
    }

    /// Проверить, есть ли метаданные
    pub fn has_metadata(&self) -> bool {
        self.metadata.is_some()
    }

    /// Получить общий размер данных
    pub fn total_data_size(&self) -> usize {
        self.data.len() + self.additional_blocks.iter().map(|b| b.data.len()).sum::<usize>()
    }

    /// Получить количество блоков
    pub fn block_count(&self) -> usize {
        1 + self.additional_blocks.len()
    }
}

/// Блок данных
#[derive(Debug, Clone, PartialEq)]
pub struct DataBlock {
    /// Идентификатор блока
    pub id: u32,
    /// Тип блока
    pub block_type: BlockType,
    /// Данные блока
    pub data: Vec<u8>,
    /// Флаги блока
    pub flags: u32,
}

/// Тип блока данных
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BlockType {
    /// Основные данные
    Main,
    /// Метаданные
    Metadata,
    /// Индекс
    Index,
    /// Резервная копия
    Backup,
    /// Пользовательский тип
    Custom(u32),
}

impl fmt::Display for BlockType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BlockType::Main => write!(f, "Main"),
            BlockType::Metadata => write!(f, "Metadata"),
            BlockType::Index => write!(f, "Index"),
            BlockType::Backup => write!(f, "Backup"),
            BlockType::Custom(id) => write!(f, "Custom({})", id),
        }
    }
}

/// Статистика парсинга
#[derive(Debug, Clone, Default)]
pub struct ParseStats {
    /// Время парсинга в миллисекундах
    pub parse_time_ms: u64,
    /// Количество прочитанных байт
    pub bytes_parsed: usize,
    /// Количество ошибок
    pub error_count: u32,
    /// Количество предупреждений
    pub warning_count: u32,
}

use std::fmt;
