//! Парсинг метаданных

use crate::error::{parser::ParsingError, Result};
use crate::format::metadata::{Metadata, ContentType, Encoding, Compression};
use nom::{
    bytes::complete::{tag, take_while1},
    number::complete::{le_u32, le_u8},
    sequence::{tuple, terminated},
    multi::many0,
    IResult,
};

/// Парсинг метаданных
pub fn parse_metadata(input: &[u8]) -> Result<(&[u8], Metadata), ParsingError> {
    let result = metadata_parser(input);
    
    match result {
        Ok((remaining, (version, content_type, encoding, compression, properties, extra_data, metadata_crc))) => {
            let metadata = Metadata {
                version,
                content_type: ContentType::from_u32(content_type)
                    .ok_or_else(|| ParsingError::InvalidMetadata {
                        position: 4,
                        message: format!("Некорректный тип содержимого: {}", content_type),
                    })?,
                encoding: Encoding::from_u32(encoding)
                    .ok_or_else(|| ParsingError::InvalidMetadata {
                        position: 8,
                        message: format!("Некорректная кодировка: {}", encoding),
                    })?,
                compression: Compression::from_u32(compression)
                    .ok_or_else(|| ParsingError::InvalidMetadata {
                        position: 12,
                        message: format!("Некорректное сжатие: {}", compression),
                    })?,
                properties,
                extra_data: extra_data.to_vec(),
                metadata_crc,
            };
            Ok((remaining, metadata))
        }
        Err(nom::Err::Incomplete(_)) => {
            Err(ParsingError::InsufficientData {
                required: 20, // Минимальный размер метаданных
                available: input.len(),
            })
        }
        Err(nom::Err::Error(e)) | Err(nom::Err::Failure(e)) => {
            Err(ParsingError::InvalidMetadata {
                position: e.input.len(),
                message: format!("Ошибка парсинга метаданных: {:?}", e.code),
            })
        }
    }
}

/// Парсер метаданных с использованием nom
fn metadata_parser(input: &[u8]) -> IResult<&[u8], (u32, u32, u32, u32, std::collections::HashMap<String, String>, &[u8], u32)> {
    let (input, version) = le_u32(input)?;
    let (input, content_type) = le_u32(input)?;
    let (input, encoding) = le_u32(input)?;
    let (input, compression) = le_u32(input)?;
    
    // Парсим свойства
    let (input, properties) = parse_properties(input)?;
    
    // Остальные данные - это extra_data + CRC
    let extra_data_size = input.len() - 4; // Минус CRC
    let (input, extra_data) = take(extra_data_size)(input)?;
    let (input, metadata_crc) = le_u32(input)?;
    
    Ok((input, (version, content_type, encoding, compression, properties, extra_data, metadata_crc)))
}

/// Парсинг свойств (ключ-значение пары)
fn parse_properties(input: &[u8]) -> IResult<&[u8], std::collections::HashMap<String, String>> {
    let mut properties = std::collections::HashMap::new();
    let mut remaining = input;
    
    while !remaining.is_empty() {
        match parse_property_pair(remaining) {
            Ok((new_remaining, (key, value))) => {
                properties.insert(key, value);
                remaining = new_remaining;
            }
            Err(_) => break,
        }
    }
    
    Ok((remaining, properties))
}

/// Парсинг пары ключ-значение
fn parse_property_pair(input: &[u8]) -> IResult<&[u8], (String, String)> {
    let (input, key) = parse_null_terminated_string(input)?;
    let (input, value) = parse_null_terminated_string(input)?;
    
    Ok((input, (key, value)))
}

/// Парсинг строки с нулевым терминатором
fn parse_null_terminated_string(input: &[u8]) -> IResult<&[u8], String> {
    let (input, bytes) = take_while1(|b| b != 0)(input)?;
    let (input, _) = tag(b"\0")(input)?;
    
    let string = String::from_utf8_lossy(bytes).to_string();
    Ok((input, string))
}

/// Парсинг метаданных с валидацией
pub fn parse_metadata_with_validation(input: &[u8]) -> Result<(&[u8], Metadata), ParsingError> {
    let (remaining, metadata) = parse_metadata(input)?;
    
    // Валидируем метаданные
    validate_metadata(&metadata)?;
    
    Ok((remaining, metadata))
}

/// Валидация метаданных
pub fn validate_metadata(metadata: &Metadata) -> Result<(), ParsingError> {
    // Проверяем версию
    if metadata.version == 0 {
        return Err(ParsingError::InvalidMetadata {
            position: 0,
            message: "Версия метаданных не может быть нулевой".to_string(),
        });
    }
    
    // Проверяем размер метаданных
    if metadata.size() > 1024 * 1024 { // 1 MB максимум
        return Err(ParsingError::InvalidMetadata {
            position: 0,
            message: "Метаданные слишком большие".to_string(),
        });
    }
    
    // Проверяем свойства
    for (key, value) in &metadata.properties {
        if key.is_empty() || key.len() > 256 {
            return Err(ParsingError::InvalidMetadata {
                position: 0,
                message: format!("Некорректный ключ: '{}'", key),
            });
        }
        
        if value.len() > 1024 {
            return Err(ParsingError::InvalidMetadata {
                position: 0,
                message: format!("Значение слишком длинное для ключа: '{}'", key),
            });
        }
    }
    
    // Проверяем CRC
    if !metadata.verify_crc() {
        return Err(ParsingError::InvalidMetadata {
            position: 0,
            message: "Несоответствие CRC метаданных".to_string(),
        });
    }
    
    Ok(())
}

/// Парсинг метаданных из JSON
pub fn parse_metadata_from_json(input: &[u8]) -> Result<Metadata, ParsingError> {
    let json_str = String::from_utf8_lossy(input);
    
    #[derive(serde::Deserialize)]
    struct JsonMetadata {
        version: Option<u32>,
        content_type: Option<String>,
        encoding: Option<String>,
        compression: Option<String>,
        properties: Option<std::collections::HashMap<String, String>>,
    }
    
    let json_metadata: JsonMetadata = serde_json::from_str(&json_str)
        .map_err(|e| ParsingError::InvalidMetadata {
            position: 0,
            message: format!("Ошибка парсинга JSON: {}", e),
        })?;
    
    let content_type = match json_metadata.content_type.as_deref() {
        Some("binary") => ContentType::Binary,
        Some("text") => ContentType::Text,
        Some("json") => ContentType::Json,
        Some("xml") => ContentType::Xml,
        Some("image") => ContentType::Image,
        Some("audio") => ContentType::Audio,
        Some("video") => ContentType::Video,
        Some("archive") => ContentType::Archive,
        Some("database") => ContentType::Database,
        _ => ContentType::Binary,
    };
    
    let encoding = match json_metadata.encoding.as_deref() {
        Some("utf-8") => Encoding::Utf8,
        Some("utf-16") => Encoding::Utf16,
        Some("utf-32") => Encoding::Utf32,
        Some("ascii") => Encoding::Ascii,
        Some("latin-1") => Encoding::Latin1,
        Some("windows-1252") => Encoding::Windows1252,
        _ => Encoding::Utf8,
    };
    
    let compression = match json_metadata.compression.as_deref() {
        Some("gzip") => Compression::Gzip,
        Some("deflate") => Compression::Deflate,
        Some("lz4") => Compression::Lz4,
        Some("zstd") => Compression::Zstd,
        _ => Compression::None,
    };
    
    let mut metadata = Metadata::new(content_type);
    metadata.encoding = encoding;
    metadata.compression = compression;
    
    if let Some(version) = json_metadata.version {
        metadata.version = version;
    }
    
    if let Some(properties) = json_metadata.properties {
        metadata.properties = properties;
        metadata.metadata_crc = metadata.calculate_crc();
    }
    
    Ok(metadata)
}

/// Сериализация метаданных в JSON
pub fn serialize_metadata_to_json(metadata: &Metadata) -> Result<String, ParsingError> {
    #[derive(serde::Serialize)]
    struct JsonMetadata {
        version: u32,
        content_type: String,
        encoding: String,
        compression: String,
        properties: std::collections::HashMap<String, String>,
    }
    
    let json_metadata = JsonMetadata {
        version: metadata.version,
        content_type: metadata.content_type.to_string(),
        encoding: metadata.encoding.to_string(),
        compression: metadata.compression.to_string(),
        properties: metadata.properties.clone(),
    };
    
    serde_json::to_string(&json_metadata)
        .map_err(|e| ParsingError::InvalidMetadata {
            position: 0,
            message: format!("Ошибка сериализации JSON: {}", e),
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_metadata() {
        let mut data = Vec::new();
        data.extend_from_slice(&1u32.to_le_bytes()); // version
        data.extend_from_slice(&(ContentType::Text as u32).to_le_bytes());
        data.extend_from_slice(&(Encoding::Utf8 as u32).to_le_bytes());
        data.extend_from_slice(&(Compression::None as u32).to_le_bytes());
        
        // Свойства: key1\0value1\0key2\0value2\0
        data.extend_from_slice(b"key1\0value1\0key2\0value2\0");
        
        // Дополнительные данные
        data.extend_from_slice(b"extra");
        
        // CRC (заглушка)
        data.extend_from_slice(&0u32.to_le_bytes());
        
        // Вычисляем правильный CRC
        let metadata = Metadata::deserialize(&data).unwrap();
        data.truncate(data.len() - 4);
        data.extend_from_slice(&metadata.metadata_crc.to_le_bytes());
        
        let (remaining, parsed_metadata) = parse_metadata(&data).unwrap();
        assert_eq!(remaining.len(), 0);
        assert_eq!(parsed_metadata.version, 1);
        assert_eq!(parsed_metadata.content_type, ContentType::Text);
        assert_eq!(parsed_metadata.encoding, Encoding::Utf8);
        assert_eq!(parsed_metadata.compression, Compression::None);
        assert_eq!(parsed_metadata.properties.len(), 2);
        assert_eq!(parsed_metadata.get_property("key1"), Some(&"value1".to_string()));
    }

    #[test]
    fn test_parse_null_terminated_string() {
        let data = b"hello\0world\0";
        let (remaining, string1) = parse_null_terminated_string(data).unwrap();
        assert_eq!(string1, "hello");
        
        let (remaining, string2) = parse_null_terminated_string(remaining).unwrap();
        assert_eq!(string2, "world");
        assert_eq!(remaining.len(), 0);
    }

    #[test]
    fn test_validate_metadata() {
        let metadata = Metadata::new(ContentType::Text);
        assert!(validate_metadata(&metadata).is_ok());
        
        let mut invalid_metadata = metadata.clone();
        invalid_metadata.version = 0;
        assert!(validate_metadata(&invalid_metadata).is_err());
    }

    #[test]
    fn test_parse_metadata_from_json() {
        let json = r#"{
            "version": 1,
            "content_type": "text",
            "encoding": "utf-8",
            "compression": "none",
            "properties": {
                "author": "test",
                "version": "1.0"
            }
        }"#;
        
        let metadata = parse_metadata_from_json(json.as_bytes()).unwrap();
        assert_eq!(metadata.version, 1);
        assert_eq!(metadata.content_type, ContentType::Text);
        assert_eq!(metadata.encoding, Encoding::Utf8);
        assert_eq!(metadata.compression, Compression::None);
        assert_eq!(metadata.get_property("author"), Some(&"test".to_string()));
    }

    #[test]
    fn test_serialize_metadata_to_json() {
        let mut metadata = Metadata::new(ContentType::Json);
        metadata.set_property("test".to_string(), "value".to_string());
        
        let json = serialize_metadata_to_json(&metadata).unwrap();
        assert!(json.contains("\"test\":\"value\""));
        assert!(json.contains("\"JSON\""));
    }
}
