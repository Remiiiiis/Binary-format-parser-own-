//! Метаданные

use crate::error::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Метаданные файла
#[derive(Debug, Clone, PartialEq)]
pub struct Metadata {
    /// Версия метаданных
    pub version: u32,
    /// Тип содержимого
    pub content_type: ContentType,
    /// Кодировка
    pub encoding: Encoding,
    /// Сжатие
    pub compression: Compression,
    /// Словарь ключ-значение
    pub properties: HashMap<String, String>,
    /// Дополнительные данные
    pub extra_data: Vec<u8>,
    /// CRC метаданных
    pub metadata_crc: u32,
}

impl Metadata {
    /// Создать новые метаданные
    pub fn new(content_type: ContentType) -> Self {
        let mut metadata = Self {
            version: 1,
            content_type,
            encoding: Encoding::Utf8,
            compression: Compression::None,
            properties: HashMap::new(),
            extra_data: Vec::new(),
            metadata_crc: 0,
        };

        metadata.metadata_crc = metadata.calculate_crc();
        metadata
    }

    /// Вычислить CRC метаданных
    pub fn calculate_crc(&self) -> u32 {
        use crc::{Crc, CRC_32_ISO_HDLC};
        let crc = Crc::<u32>::new(&CRC_32_ISO_HDLC);
        
        let mut data = Vec::new();
        data.extend_from_slice(&self.version.to_le_bytes());
        data.extend_from_slice(&(self.content_type as u32).to_le_bytes());
        data.extend_from_slice(&(self.encoding as u32).to_le_bytes());
        data.extend_from_slice(&(self.compression as u32).to_le_bytes());
        
        // Добавляем свойства
        for (key, value) in &self.properties {
            data.extend_from_slice(key.as_bytes());
            data.push(0); // Разделитель
            data.extend_from_slice(value.as_bytes());
            data.push(0); // Разделитель
        }
        
        data.extend_from_slice(&self.extra_data);
        
        crc.checksum(&data)
    }

    /// Проверить CRC метаданных
    pub fn verify_crc(&self) -> bool {
        self.calculate_crc() == self.metadata_crc
    }

    /// Добавить свойство
    pub fn set_property(&mut self, key: String, value: String) {
        self.properties.insert(key, value);
        self.metadata_crc = self.calculate_crc();
    }

    /// Получить свойство
    pub fn get_property(&self, key: &str) -> Option<&String> {
        self.properties.get(key)
    }

    /// Удалить свойство
    pub fn remove_property(&mut self, key: &str) -> Option<String> {
        let result = self.properties.remove(key);
        if result.is_some() {
            self.metadata_crc = self.calculate_crc();
        }
        result
    }

    /// Получить размер метаданных
    pub fn size(&self) -> usize {
        let mut size = 16; // Базовый размер
        size += self.properties.iter()
            .map(|(k, v)| k.len() + v.len() + 2) // +2 для разделителей
            .sum::<usize>();
        size += self.extra_data.len();
        size += 4; // CRC
        size
    }

    /// Сериализовать метаданные
    pub fn serialize(&self) -> Vec<u8> {
        let mut data = Vec::with_capacity(self.size());
        
        data.extend_from_slice(&self.version.to_le_bytes());
        data.extend_from_slice(&(self.content_type as u32).to_le_bytes());
        data.extend_from_slice(&(self.encoding as u32).to_le_bytes());
        data.extend_from_slice(&(self.compression as u32).to_le_bytes());
        
        // Сериализуем свойства
        for (key, value) in &self.properties {
            data.extend_from_slice(key.as_bytes());
            data.push(0); // Разделитель
            data.extend_from_slice(value.as_bytes());
            data.push(0); // Разделитель
        }
        
        data.extend_from_slice(&self.extra_data);
        data.extend_from_slice(&self.metadata_crc.to_le_bytes());
        
        data
    }

    /// Десериализовать метаданные
    pub fn deserialize(data: &[u8]) -> Result<Self> {
        if data.len() < 20 {
            return Err(crate::error::ParserError::Parsing(
                crate::error::parser::ParsingError::InsufficientData {
                    required: 20,
                    available: data.len(),
                }
            ));
        }

        let version = u32::from_le_bytes([data[0], data[1], data[2], data[3]]);
        let content_type = ContentType::from_u32(
            u32::from_le_bytes([data[4], data[5], data[6], data[7]])
        ).ok_or_else(|| crate::error::ParserError::Validation(
            crate::error::validation::ValidationError::MetadataError {
                position: 4,
                message: "Некорректный тип содержимого".to_string(),
            }
        ))?;
        let encoding = Encoding::from_u32(
            u32::from_le_bytes([data[8], data[9], data[10], data[11]])
        ).ok_or_else(|| crate::error::ParserError::Validation(
            crate::error::validation::ValidationError::MetadataError {
                position: 8,
                message: "Некорректная кодировка".to_string(),
            }
        ))?;
        let compression = Compression::from_u32(
            u32::from_le_bytes([data[12], data[13], data[14], data[15]])
        ).ok_or_else(|| crate::error::ParserError::Validation(
            crate::error::validation::ValidationError::MetadataError {
                position: 12,
                message: "Некорректное сжатие".to_string(),
            }
        ))?;

        // Парсим свойства
        let mut properties = HashMap::new();
        let mut pos = 16;
        
        while pos < data.len() - 4 {
            // Ищем конец ключа
            let key_start = pos;
            while pos < data.len() - 4 && data[pos] != 0 {
                pos += 1;
            }
            if pos >= data.len() - 4 {
                break;
            }
            let key = String::from_utf8_lossy(&data[key_start..pos]).to_string();
            pos += 1; // Пропускаем разделитель
            
            // Ищем конец значения
            let value_start = pos;
            while pos < data.len() - 4 && data[pos] != 0 {
                pos += 1;
            }
            if pos >= data.len() - 4 {
                break;
            }
            let value = String::from_utf8_lossy(&data[value_start..pos]).to_string();
            pos += 1; // Пропускаем разделитель
            
            properties.insert(key, value);
        }

        // Читаем дополнительные данные
        let extra_data_size = data.len() - pos - 4;
        let extra_data = data[pos..pos + extra_data_size].to_vec();
        pos += extra_data_size;

        let metadata_crc = u32::from_le_bytes([
            data[pos], data[pos + 1], data[pos + 2], data[pos + 3]
        ]);

        let metadata = Self {
            version,
            content_type,
            encoding,
            compression,
            properties,
            extra_data,
            metadata_crc,
        };

        if !metadata.verify_crc() {
            return Err(crate::error::ParserError::Validation(
                crate::error::validation::ValidationError::MetadataError {
                    position: 0,
                    message: "Некорректные метаданные".to_string(),
                }
            ));
        }

        Ok(metadata)
    }
}

/// Тип содержимого
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum ContentType {
    /// Бинарные данные
    Binary = 0,
    /// Текстовые данные
    Text = 1,
    /// JSON данные
    Json = 2,
    /// XML данные
    Xml = 3,
    /// Изображение
    Image = 4,
    /// Аудио
    Audio = 5,
    /// Видео
    Video = 6,
    /// Архив
    Archive = 7,
    /// База данных
    Database = 8,
    /// Пользовательский тип
    Custom = 255,
}

impl ContentType {
    /// Преобразовать из u32
    pub fn from_u32(value: u32) -> Option<Self> {
        match value {
            0 => Some(Self::Binary),
            1 => Some(Self::Text),
            2 => Some(Self::Json),
            3 => Some(Self::Xml),
            4 => Some(Self::Image),
            5 => Some(Self::Audio),
            6 => Some(Self::Video),
            7 => Some(Self::Archive),
            8 => Some(Self::Database),
            255 => Some(Self::Custom),
            _ => None,
        }
    }
}

impl std::fmt::Display for ContentType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ContentType::Binary => write!(f, "Binary"),
            ContentType::Text => write!(f, "Text"),
            ContentType::Json => write!(f, "JSON"),
            ContentType::Xml => write!(f, "XML"),
            ContentType::Image => write!(f, "Image"),
            ContentType::Audio => write!(f, "Audio"),
            ContentType::Video => write!(f, "Video"),
            ContentType::Archive => write!(f, "Archive"),
            ContentType::Database => write!(f, "Database"),
            ContentType::Custom => write!(f, "Custom"),
        }
    }
}

/// Кодировка
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum Encoding {
    /// UTF-8
    Utf8 = 0,
    /// UTF-16
    Utf16 = 1,
    /// UTF-32
    Utf32 = 2,
    /// ASCII
    Ascii = 3,
    /// Latin-1
    Latin1 = 4,
    /// Windows-1252
    Windows1252 = 5,
    /// Пользовательская кодировка
    Custom = 255,
}

impl Encoding {
    /// Преобразовать из u32
    pub fn from_u32(value: u32) -> Option<Self> {
        match value {
            0 => Some(Self::Utf8),
            1 => Some(Self::Utf16),
            2 => Some(Self::Utf32),
            3 => Some(Self::Ascii),
            4 => Some(Self::Latin1),
            5 => Some(Self::Windows1252),
            255 => Some(Self::Custom),
            _ => None,
        }
    }
}

impl std::fmt::Display for Encoding {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Encoding::Utf8 => write!(f, "UTF-8"),
            Encoding::Utf16 => write!(f, "UTF-16"),
            Encoding::Utf32 => write!(f, "UTF-32"),
            Encoding::Ascii => write!(f, "ASCII"),
            Encoding::Latin1 => write!(f, "Latin-1"),
            Encoding::Windows1252 => write!(f, "Windows-1252"),
            Encoding::Custom => write!(f, "Custom"),
        }
    }
}

/// Сжатие
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum Compression {
    /// Без сжатия
    None = 0,
    /// Gzip
    Gzip = 1,
    /// Deflate
    Deflate = 2,
    /// LZ4
    Lz4 = 3,
    /// Zstd
    Zstd = 4,
    /// Пользовательское сжатие
    Custom = 255,
}

impl Compression {
    /// Преобразовать из u32
    pub fn from_u32(value: u32) -> Option<Self> {
        match value {
            0 => Some(Self::None),
            1 => Some(Self::Gzip),
            2 => Some(Self::Deflate),
            3 => Some(Self::Lz4),
            4 => Some(Self::Zstd),
            255 => Some(Self::Custom),
            _ => None,
        }
    }
}

impl std::fmt::Display for Compression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Compression::None => write!(f, "None"),
            Compression::Gzip => write!(f, "Gzip"),
            Compression::Deflate => write!(f, "Deflate"),
            Compression::Lz4 => write!(f, "LZ4"),
            Compression::Zstd => write!(f, "Zstd"),
            Compression::Custom => write!(f, "Custom"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_metadata_creation() {
        let metadata = Metadata::new(ContentType::Text);
        assert_eq!(metadata.content_type, ContentType::Text);
        assert_eq!(metadata.encoding, Encoding::Utf8);
        assert_eq!(metadata.compression, Compression::None);
        assert!(metadata.verify_crc());
    }

    #[test]
    fn test_metadata_properties() {
        let mut metadata = Metadata::new(ContentType::Text);
        
        metadata.set_property("author".to_string(), "Test User".to_string());
        metadata.set_property("version".to_string(), "1.0".to_string());
        
        assert_eq!(metadata.get_property("author"), Some(&"Test User".to_string()));
        assert_eq!(metadata.get_property("version"), Some(&"1.0".to_string()));
        assert_eq!(metadata.get_property("nonexistent"), None);
        
        let removed = metadata.remove_property("author");
        assert_eq!(removed, Some("Test User".to_string()));
        assert_eq!(metadata.get_property("author"), None);
    }

    #[test]
    fn test_metadata_serialization() {
        let mut metadata = Metadata::new(ContentType::Json);
        metadata.set_property("key".to_string(), "value".to_string());
        
        let data = metadata.serialize();
        let deserialized = Metadata::deserialize(&data).unwrap();
        
        assert_eq!(metadata, deserialized);
    }

    #[test]
    fn test_content_type_conversion() {
        assert_eq!(ContentType::from_u32(0), Some(ContentType::Binary));
        assert_eq!(ContentType::from_u32(1), Some(ContentType::Text));
        assert_eq!(ContentType::from_u32(999), None);
    }

    #[test]
    fn test_encoding_conversion() {
        assert_eq!(Encoding::from_u32(0), Some(Encoding::Utf8));
        assert_eq!(Encoding::from_u32(1), Some(Encoding::Utf16));
        assert_eq!(Encoding::from_u32(999), None);
    }

    #[test]
    fn test_compression_conversion() {
        assert_eq!(Compression::from_u32(0), Some(Compression::None));
        assert_eq!(Compression::from_u32(1), Some(Compression::Gzip));
        assert_eq!(Compression::from_u32(999), None);
    }
}
