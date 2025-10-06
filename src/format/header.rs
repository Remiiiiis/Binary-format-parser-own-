//! Структуры заголовков

use crate::error::Result;
use serde::{Deserialize, Serialize};
use std::fmt;

/// Заголовок файла
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Header {
    /// Сигнатура файла (4 байта)
    pub signature: [u8; 4],
    /// Версия формата
    pub version: u32,
    /// Флаги
    pub flags: u32,
    /// Размер заголовка
    pub header_size: u32,
    /// Размер метаданных
    pub metadata_size: u32,
    /// Размер данных
    pub data_size: u32,
    /// CRC заголовка
    pub header_crc: u32,
    /// Временная метка создания
    pub timestamp: u64,
}

impl Header {
    /// Размер заголовка в байтах
    pub const SIZE: usize = 40;

    /// Создать новый заголовок
    pub fn new(version: u32, data_size: u32) -> Self {
        let mut header = Self {
            signature: *b"BFMT",
            version,
            flags: 0,
            header_size: Self::SIZE as u32,
            metadata_size: 0,
            data_size,
            header_crc: 0,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
        };

        // Вычисляем CRC заголовка
        header.header_crc = header.calculate_crc();
        header
    }

    /// Вычислить CRC заголовка
    pub fn calculate_crc(&self) -> u32 {
        use crc::{Crc, CRC_32_ISO_HDLC};
        let crc = Crc::<u32>::new(&CRC_32_ISO_HDLC);
        
        let mut data = Vec::new();
        data.extend_from_slice(&self.signature);
        data.extend_from_slice(&self.version.to_le_bytes());
        data.extend_from_slice(&self.flags.to_le_bytes());
        data.extend_from_slice(&self.header_size.to_le_bytes());
        data.extend_from_slice(&self.metadata_size.to_le_bytes());
        data.extend_from_slice(&self.data_size.to_le_bytes());
        // Не включаем CRC в вычисление
        data.extend_from_slice(&self.timestamp.to_le_bytes());
        
        crc.checksum(&data)
    }

    /// Проверить CRC заголовка
    pub fn verify_crc(&self) -> bool {
        self.calculate_crc() == self.header_crc
    }

    /// Проверить сигнатуру
    pub fn verify_signature(&self) -> bool {
        self.signature == *b"BFMT"
    }

    /// Проверить валидность заголовка
    pub fn is_valid(&self) -> bool {
        self.verify_signature() && self.verify_crc()
    }

    /// Получить флаг
    pub fn has_flag(&self, flag: HeaderFlag) -> bool {
        self.flags & (flag as u32) != 0
    }

    /// Установить флаг
    pub fn set_flag(&mut self, flag: HeaderFlag, enabled: bool) {
        if enabled {
            self.flags |= flag as u32;
        } else {
            self.flags &= !(flag as u32);
        }
        // Пересчитываем CRC
        self.header_crc = self.calculate_crc();
    }

    /// Получить общий размер файла
    pub fn total_size(&self) -> u64 {
        self.header_size as u64 + self.metadata_size as u64 + self.data_size as u64
    }

    /// Сериализовать заголовок в байты
    pub fn serialize(&self) -> Vec<u8> {
        let mut data = Vec::with_capacity(Self::SIZE);
        
        data.extend_from_slice(&self.signature);
        data.extend_from_slice(&self.version.to_le_bytes());
        data.extend_from_slice(&self.flags.to_le_bytes());
        data.extend_from_slice(&self.header_size.to_le_bytes());
        data.extend_from_slice(&self.metadata_size.to_le_bytes());
        data.extend_from_slice(&self.data_size.to_le_bytes());
        data.extend_from_slice(&self.header_crc.to_le_bytes());
        data.extend_from_slice(&self.timestamp.to_le_bytes());
        
        data
    }

    /// Десериализовать заголовок из байтов
    pub fn deserialize(data: &[u8]) -> Result<Self> {
        if data.len() < Self::SIZE {
            return Err(crate::error::ParserError::Parsing(
                crate::error::parser::ParsingError::InsufficientData {
                    required: Self::SIZE,
                    available: data.len(),
                }
            ));
        }

        let signature = [data[0], data[1], data[2], data[3]];
        let version = u32::from_le_bytes([data[4], data[5], data[6], data[7]]);
        let flags = u32::from_le_bytes([data[8], data[9], data[10], data[11]]);
        let header_size = u32::from_le_bytes([data[12], data[13], data[14], data[15]]);
        let metadata_size = u32::from_le_bytes([data[16], data[17], data[18], data[19]]);
        let data_size = u32::from_le_bytes([data[20], data[21], data[22], data[23]]);
        let header_crc = u32::from_le_bytes([data[24], data[25], data[26], data[27]]);
        let timestamp = u64::from_le_bytes([
            data[28], data[29], data[30], data[31],
            data[32], data[33], data[34], data[35],
        ]);

        let header = Self {
            signature,
            version,
            flags,
            header_size,
            metadata_size,
            data_size,
            header_crc,
            timestamp,
        };

        // Проверяем валидность
        if !header.is_valid() {
            return Err(crate::error::ParserError::Validation(
                crate::error::validation::ValidationError::FormatError {
                    position: 0,
                    message: "Некорректный заголовок".to_string(),
                }
            ));
        }

        Ok(header)
    }
}

/// Флаги заголовка
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum HeaderFlag {
    /// Сжатие включено
    Compression = 0x00000001,
    /// Шифрование включено
    Encryption = 0x00000002,
    /// Метаданные присутствуют
    HasMetadata = 0x00000004,
    /// Индекс присутствует
    HasIndex = 0x00000008,
    /// Резервная копия присутствует
    HasBackup = 0x00000010,
    /// Проверка целостности включена
    IntegrityCheck = 0x00000020,
    /// Расширенные флаги присутствуют
    ExtendedFlags = 0x00000040,
    /// Пользовательские данные присутствуют
    HasUserData = 0x00000080,
}

impl fmt::Display for HeaderFlag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HeaderFlag::Compression => write!(f, "Compression"),
            HeaderFlag::Encryption => write!(f, "Encryption"),
            HeaderFlag::HasMetadata => write!(f, "HasMetadata"),
            HeaderFlag::HasIndex => write!(f, "HasIndex"),
            HeaderFlag::HasBackup => write!(f, "HasBackup"),
            HeaderFlag::IntegrityCheck => write!(f, "IntegrityCheck"),
            HeaderFlag::ExtendedFlags => write!(f, "ExtendedFlags"),
            HeaderFlag::HasUserData => write!(f, "HasUserData"),
        }
    }
}

/// Расширенный заголовок (опциональный)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtendedHeader {
    /// Размер расширенного заголовка
    pub size: u32,
    /// Дополнительные флаги
    pub extended_flags: u64,
    /// Пользовательские данные
    pub user_data: Vec<u8>,
    /// CRC расширенного заголовка
    pub extended_crc: u32,
}

impl ExtendedHeader {
    /// Создать новый расширенный заголовок
    pub fn new(user_data: Vec<u8>) -> Self {
        let mut header = Self {
            size: (16 + user_data.len()) as u32,
            extended_flags: 0,
            user_data,
            extended_crc: 0,
        };

        header.extended_crc = header.calculate_crc();
        header
    }

    /// Вычислить CRC расширенного заголовка
    pub fn calculate_crc(&self) -> u32 {
        use crc::{Crc, CRC_32_ISO_HDLC};
        let crc = Crc::<u32>::new(&CRC_32_ISO_HDLC);
        
        let mut data = Vec::new();
        data.extend_from_slice(&self.size.to_le_bytes());
        data.extend_from_slice(&self.extended_flags.to_le_bytes());
        data.extend_from_slice(&self.user_data);
        
        crc.checksum(&data)
    }

    /// Проверить CRC расширенного заголовка
    pub fn verify_crc(&self) -> bool {
        self.calculate_crc() == self.extended_crc
    }

    /// Сериализовать расширенный заголовок
    pub fn serialize(&self) -> Vec<u8> {
        let mut data = Vec::with_capacity(self.size as usize);
        
        data.extend_from_slice(&self.size.to_le_bytes());
        data.extend_from_slice(&self.extended_flags.to_le_bytes());
        data.extend_from_slice(&self.user_data);
        data.extend_from_slice(&self.extended_crc.to_le_bytes());
        
        data
    }

    /// Десериализовать расширенный заголовок
    pub fn deserialize(data: &[u8]) -> Result<Self> {
        if data.len() < 16 {
            return Err(crate::error::ParserError::Parsing(
                crate::error::parser::ParsingError::InsufficientData {
                    required: 16,
                    available: data.len(),
                }
            ));
        }

        let size = u32::from_le_bytes([data[0], data[1], data[2], data[3]]);
        let extended_flags = u64::from_le_bytes([
            data[4], data[5], data[6], data[7],
            data[8], data[9], data[10], data[11],
        ]);
        
        if data.len() < size as usize {
            return Err(crate::error::ParserError::Parsing(
                crate::error::parser::ParsingError::InsufficientData {
                    required: size as usize,
                    available: data.len(),
                }
            ));
        }

        let user_data_size = size as usize - 16;
        let user_data = data[12..12 + user_data_size].to_vec();
        let extended_crc = u32::from_le_bytes([
            data[12 + user_data_size],
            data[13 + user_data_size],
            data[14 + user_data_size],
            data[15 + user_data_size],
        ]);

        let header = Self {
            size,
            extended_flags,
            user_data,
            extended_crc,
        };

        if !header.verify_crc() {
            return Err(crate::error::ParserError::Validation(
                crate::error::validation::ValidationError::FormatError {
                    position: 0,
                    message: "Некорректный расширенный заголовок".to_string(),
                }
            ));
        }

        Ok(header)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_header_creation() {
        let header = Header::new(1, 1024);
        assert_eq!(header.signature, *b"BFMT");
        assert_eq!(header.version, 1);
        assert_eq!(header.data_size, 1024);
        assert!(header.is_valid());
    }

    #[test]
    fn test_header_serialization() {
        let header = Header::new(1, 1024);
        let data = header.serialize();
        assert_eq!(data.len(), Header::SIZE);
        
        let deserialized = Header::deserialize(&data).unwrap();
        assert_eq!(header, deserialized);
    }

    #[test]
    fn test_header_flags() {
        let mut header = Header::new(1, 1024);
        
        assert!(!header.has_flag(HeaderFlag::Compression));
        header.set_flag(HeaderFlag::Compression, true);
        assert!(header.has_flag(HeaderFlag::Compression));
        
        header.set_flag(HeaderFlag::Compression, false);
        assert!(!header.has_flag(HeaderFlag::Compression));
    }

    #[test]
    fn test_extended_header() {
        let user_data = vec![1, 2, 3, 4];
        let header = ExtendedHeader::new(user_data.clone());
        assert_eq!(header.user_data, user_data);
        assert!(header.verify_crc());
        
        let data = header.serialize();
        let deserialized = ExtendedHeader::deserialize(&data).unwrap();
        assert_eq!(header, deserialized);
    }

    #[test]
    fn test_header_invalid_data() {
        let data = vec![0u8; 10]; // Недостаточно данных
        assert!(Header::deserialize(&data).is_err());
    }
}
