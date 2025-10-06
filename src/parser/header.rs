//! Парсинг заголовков

use crate::error::{parser::ParsingError, Result};
use crate::format::header::{Header, HeaderFlag};
use nom::{
    bytes::complete::tag,
    number::complete::{le_u32, le_u64},
    sequence::tuple,
    IResult,
};

/// Парсинг заголовка файла
pub fn parse_header(input: &[u8]) -> Result<(&[u8], Header), ParsingError> {
    let result = header_parser(input);
    
    match result {
        Ok((remaining, header_data)) => {
            let header = Header {
                signature: [header_data.0[0], header_data.0[1], header_data.0[2], header_data.0[3]],
                version: header_data.1,
                flags: header_data.2,
                header_size: header_data.3,
                metadata_size: header_data.4,
                data_size: header_data.5,
                header_crc: header_data.6,
                timestamp: header_data.7,
            };
            Ok((remaining, header))
        }
        Err(nom::Err::Incomplete(_)) => {
            Err(ParsingError::InsufficientData {
                required: Header::SIZE,
                available: input.len(),
            })
        }
        Err(nom::Err::Error(e)) | Err(nom::Err::Failure(e)) => {
            Err(ParsingError::InvalidHeader {
                position: e.input.len(),
                message: format!("Ошибка парсинга заголовка: {:?}", e.code),
            })
        }
    }
}

/// Парсер заголовка с использованием nom
fn header_parser(input: &[u8]) -> IResult<&[u8], ([u8; 4], u32, u32, u32, u32, u32, u32, u64)> {
    tuple((
        tag(b"BFMT"),           // signature
        le_u32,                 // version
        le_u32,                 // flags
        le_u32,                 // header_size
        le_u32,                 // metadata_size
        le_u32,                 // data_size
        le_u32,                 // header_crc
        le_u64,                 // timestamp
    ))(input)
}

/// Парсинг расширенного заголовка
pub fn parse_extended_header(input: &[u8]) -> Result<(&[u8], crate::format::header::ExtendedHeader), ParsingError> {
    let result = extended_header_parser(input);
    
    match result {
        Ok((remaining, (size, extended_flags, user_data, extended_crc))) => {
            let header = crate::format::header::ExtendedHeader {
                size,
                extended_flags,
                user_data: user_data.to_vec(),
                extended_crc,
            };
            Ok((remaining, header))
        }
        Err(nom::Err::Incomplete(_)) => {
            Err(ParsingError::InsufficientData {
                required: 16,
                available: input.len(),
            })
        }
        Err(nom::Err::Error(e)) | Err(nom::Err::Failure(e)) => {
            Err(ParsingError::InvalidHeader {
                position: e.input.len(),
                message: format!("Ошибка парсинга расширенного заголовка: {:?}", e.code),
            })
        }
    }
}

/// Парсер расширенного заголовка
fn extended_header_parser(input: &[u8]) -> IResult<&[u8], (u32, u64, &[u8], u32)> {
    let (input, size) = le_u32(input)?;
    let (input, extended_flags) = le_u64(input)?;
    
    let user_data_size = size as usize - 16; // Размер минус поля size, extended_flags и extended_crc
    let (input, user_data) = nom::bytes::complete::take(user_data_size)(input)?;
    let (input, extended_crc) = le_u32(input)?;
    
    Ok((input, (size, extended_flags, user_data, extended_crc)))
}

/// Парсинг флагов заголовка
pub fn parse_header_flags(flags: u32) -> Vec<HeaderFlag> {
    let mut result = Vec::new();
    
    if flags & HeaderFlag::Compression as u32 != 0 {
        result.push(HeaderFlag::Compression);
    }
    if flags & HeaderFlag::Encryption as u32 != 0 {
        result.push(HeaderFlag::Encryption);
    }
    if flags & HeaderFlag::HasMetadata as u32 != 0 {
        result.push(HeaderFlag::HasMetadata);
    }
    if flags & HeaderFlag::HasIndex as u32 != 0 {
        result.push(HeaderFlag::HasIndex);
    }
    if flags & HeaderFlag::HasBackup as u32 != 0 {
        result.push(HeaderFlag::HasBackup);
    }
    if flags & HeaderFlag::IntegrityCheck as u32 != 0 {
        result.push(HeaderFlag::IntegrityCheck);
    }
    if flags & HeaderFlag::ExtendedFlags as u32 != 0 {
        result.push(HeaderFlag::ExtendedFlags);
    }
    if flags & HeaderFlag::HasUserData as u32 != 0 {
        result.push(HeaderFlag::HasUserData);
    }
    
    result
}

/// Валидация заголовка
pub fn validate_header(header: &Header) -> Result<(), ParsingError> {
    // Проверяем сигнатуру
    if header.signature != *b"BFMT" {
        return Err(ParsingError::InvalidHeader {
            position: 0,
            message: format!("Некорректная сигнатура: {:?}", header.signature),
        });
    }

    // Проверяем версию
    if header.version == 0 || header.version > 1000 {
        return Err(ParsingError::InvalidHeader {
            position: 4,
            message: format!("Некорректная версия: {}", header.version),
        });
    }

    // Проверяем размер заголовка
    if header.header_size < Header::SIZE as u32 {
        return Err(ParsingError::InvalidHeader {
            position: 12,
            message: format!("Некорректный размер заголовка: {}", header.header_size),
        });
    }

    // Проверяем CRC заголовка
    if !header.verify_crc() {
        return Err(ParsingError::InvalidHeader {
            position: 24,
            message: "Несоответствие CRC заголовка".to_string(),
        });
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_header_success() {
        let mut data = vec![0u8; Header::SIZE];
        
        // Устанавливаем правильные данные
        data[0..4].copy_from_slice(b"BFMT");
        data[4..8].copy_from_slice(&1u32.to_le_bytes());
        data[8..12].copy_from_slice(&0u32.to_le_bytes());
        data[12..16].copy_from_slice(&(Header::SIZE as u32).to_le_bytes());
        data[16..20].copy_from_slice(&0u32.to_le_bytes());
        data[20..24].copy_from_slice(&1024u32.to_le_bytes());
        data[24..28].copy_from_slice(&0u32.to_le_bytes()); // CRC будет вычислен
        data[28..36].copy_from_slice(&1234567890u64.to_le_bytes());
        
        // Вычисляем правильный CRC
        let header = Header::deserialize(&data).unwrap();
        data[24..28].copy_from_slice(&header.header_crc.to_le_bytes());
        
        let (remaining, parsed_header) = parse_header(&data).unwrap();
        assert_eq!(remaining.len(), 0);
        assert_eq!(parsed_header.signature, *b"BFMT");
        assert_eq!(parsed_header.version, 1);
        assert_eq!(parsed_header.data_size, 1024);
    }

    #[test]
    fn test_parse_header_insufficient_data() {
        let data = vec![0u8; 10]; // Недостаточно данных
        assert!(parse_header(&data).is_err());
    }

    #[test]
    fn test_parse_header_invalid_signature() {
        let mut data = vec![0u8; Header::SIZE];
        data[0..4].copy_from_slice(b"WRONG");
        
        assert!(parse_header(&data).is_err());
    }

    #[test]
    fn test_parse_header_flags() {
        let flags = HeaderFlag::Compression as u32 | HeaderFlag::HasMetadata as u32;
        let parsed_flags = parse_header_flags(flags);
        
        assert!(parsed_flags.contains(&HeaderFlag::Compression));
        assert!(parsed_flags.contains(&HeaderFlag::HasMetadata));
        assert!(!parsed_flags.contains(&HeaderFlag::Encryption));
    }

    #[test]
    fn test_validate_header() {
        let header = Header::new(1, 1024);
        assert!(validate_header(&header).is_ok());
        
        let mut invalid_header = header.clone();
        invalid_header.signature = *b"WRONG";
        assert!(validate_header(&invalid_header).is_err());
    }

    #[test]
    fn test_parse_extended_header() {
        let user_data = vec![1, 2, 3, 4];
        let extended_header = crate::format::header::ExtendedHeader::new(user_data.clone());
        let data = extended_header.serialize();
        
        let (remaining, parsed_header) = parse_extended_header(&data).unwrap();
        assert_eq!(remaining.len(), 0);
        assert_eq!(parsed_header.user_data, user_data);
    }
}
