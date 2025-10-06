//! Интеграционные тесты

use binary_format_parser::{
    Parser, ParserConfig, ValidationLevel,
    format::{Header, Metadata, ContentType, Encoding, Compression},
    format::header::HeaderFlag,
    error::ParserError,
};
use std::collections::HashMap;

#[test]
fn test_full_parsing_workflow() {
    // Создаем тестовые данные
    let mut header = Header::new(1, 100);
    header.set_flag(HeaderFlag::HasMetadata, true);
    
    let mut metadata = Metadata::new(ContentType::Text);
    metadata.encoding = Encoding::Utf8;
    metadata.compression = Compression::None;
    metadata.set_property("test".to_string(), "value".to_string());
    
    header.metadata_size = metadata.size() as u32;
    header.data_size = 50;
    
    let data = b"Hello, World! This is test data for integration test.";
    
    let mut file_data = Vec::new();
    file_data.extend_from_slice(&header.serialize());
    file_data.extend_from_slice(&metadata.serialize());
    file_data.extend_from_slice(data);
    
    // Парсим данные
    let config = ParserConfig::default();
    let parser = Parser::new(config);
    
    let result = parser.parse(&file_data).unwrap();
    
    // Проверяем результат
    assert_eq!(result.header.version, 1);
    assert_eq!(result.header.data_size, 50);
    assert!(result.has_metadata());
    
    let metadata = result.metadata.unwrap();
    assert_eq!(metadata.content_type, ContentType::Text);
    assert_eq!(metadata.encoding, Encoding::Utf8);
    assert_eq!(metadata.get_property("test"), Some(&"value".to_string()));
    
    assert_eq!(result.data, data);
    assert_eq!(result.total_data_size(), 50);
}

#[test]
fn test_error_handling() {
    let config = ParserConfig::default();
    let parser = Parser::new(config);
    
    // Тест с пустыми данными
    let result = parser.parse(&[]);
    assert!(result.is_err());
    
    // Тест с недостаточными данными
    let result = parser.parse(&[0x42, 0x46, 0x4D, 0x54]); // "BFMT"
    assert!(result.is_err());
    
    // Тест с неправильной сигнатурой
    let mut data = vec![0u8; Header::SIZE];
    data[0..4].copy_from_slice(b"WRONG");
    let result = parser.parse(&data);
    assert!(result.is_err());
}

#[test]
fn test_different_validation_levels() {
    let test_data = create_test_data();
    
    for level in [
        ValidationLevel::Minimal,
        ValidationLevel::Standard,
        ValidationLevel::Strict,
        ValidationLevel::Maximum,
    ] {
        let config = ParserConfig::builder()
            .validation_level(level)
            .crc_validation(true)
            .build();
        
        let parser = Parser::new(config);
        let result = parser.parse(&test_data);
        
        // Все уровни должны успешно парсить валидные данные
        assert!(result.is_ok());
    }
}

#[test]
fn test_crc_validation() {
    let test_data = create_test_data();
    
    // Тест с включенной проверкой CRC
    let config_with_crc = ParserConfig::builder()
        .validation_level(ValidationLevel::Standard)
        .crc_validation(true)
        .build();
    
    let parser_with_crc = Parser::new(config_with_crc);
    let result_with_crc = parser_with_crc.parse(&test_data);
    assert!(result_with_crc.is_ok());
    
    // Тест с отключенной проверкой CRC
    let config_without_crc = ParserConfig::builder()
        .validation_level(ValidationLevel::Standard)
        .crc_validation(false)
        .build();
    
    let parser_without_crc = Parser::new(config_without_crc);
    let result_without_crc = parser_without_crc.parse(&test_data);
    assert!(result_without_crc.is_ok());
}

#[test]
fn test_partial_parsing() {
    let config = ParserConfig::builder()
        .allow_partial_parsing(true)
        .build();
    
    let parser = Parser::new(config);
    
    // Создаем поврежденные данные
    let mut test_data = create_test_data();
    test_data.truncate(test_data.len() / 2); // Обрезаем половину
    
    let result = parser.parse(&test_data);
    
    // С частичным парсингом это должно работать
    assert!(result.is_ok());
}

#[test]
fn test_large_file_handling() {
    let config = ParserConfig::builder()
        .max_file_size(1024 * 1024) // 1 MB
        .build();
    
    let parser = Parser::new(config);
    
    // Создаем большой файл
    let large_data = create_large_test_data(1024 * 1024);
    
    let result = parser.parse(&large_data);
    assert!(result.is_ok());
    
    // Тест с файлом, превышающим лимит
    let config_limited = ParserConfig::builder()
        .max_file_size(1024) // 1 KB
        .build();
    
    let parser_limited = Parser::new(config_limited);
    let result_limited = parser_limited.parse(&large_data);
    assert!(result_limited.is_err());
    
    if let Err(ParserError::SizeExceeded { size, max_size }) = result_limited {
        assert!(size > max_size);
    } else {
        panic!("Ожидалась ошибка SizeExceeded");
    }
}

#[test]
fn test_metadata_properties() {
    let mut metadata = Metadata::new(ContentType::Json);
    
    // Добавляем различные типы свойств
    metadata.set_property("string_prop".to_string(), "value".to_string());
    metadata.set_property("number_prop".to_string(), "123".to_string());
    metadata.set_property("boolean_prop".to_string(), "true".to_string());
    metadata.set_property("empty_prop".to_string(), "".to_string());
    
    // Проверяем получение свойств
    assert_eq!(metadata.get_property("string_prop"), Some(&"value".to_string()));
    assert_eq!(metadata.get_property("number_prop"), Some(&"123".to_string()));
    assert_eq!(metadata.get_property("boolean_prop"), Some(&"true".to_string()));
    assert_eq!(metadata.get_property("empty_prop"), Some(&"".to_string()));
    assert_eq!(metadata.get_property("nonexistent"), None);
    
    // Удаляем свойство
    let removed = metadata.remove_property("string_prop");
    assert_eq!(removed, Some("value".to_string()));
    assert_eq!(metadata.get_property("string_prop"), None);
}

#[test]
fn test_header_flags() {
    let mut header = Header::new(1, 100);
    
    // Проверяем, что флаги изначально не установлены
    assert!(!header.has_flag(HeaderFlag::Compression));
    assert!(!header.has_flag(HeaderFlag::Encryption));
    assert!(!header.has_flag(HeaderFlag::HasMetadata));
    
    // Устанавливаем флаги
    header.set_flag(HeaderFlag::Compression, true);
    header.set_flag(HeaderFlag::HasMetadata, true);
    
    // Проверяем, что флаги установлены
    assert!(header.has_flag(HeaderFlag::Compression));
    assert!(!header.has_flag(HeaderFlag::Encryption));
    assert!(header.has_flag(HeaderFlag::HasMetadata));
    
    // Сбрасываем флаг
    header.set_flag(HeaderFlag::Compression, false);
    assert!(!header.has_flag(HeaderFlag::Compression));
}

#[test]
fn test_serialization_roundtrip() {
    // Создаем оригинальные данные
    let mut original_header = Header::new(2, 200);
    original_header.set_flag(HeaderFlag::HasMetadata, true);
    
    let mut original_metadata = Metadata::new(ContentType::Binary);
    original_metadata.encoding = Encoding::Utf16;
    original_metadata.compression = Compression::Gzip;
    original_metadata.set_property("test".to_string(), "roundtrip".to_string());
    
    original_header.metadata_size = original_metadata.size() as u32;
    original_header.data_size = 100;
    
    let original_data = b"Test data for roundtrip";
    
    // Сериализуем
    let mut serialized = Vec::new();
    serialized.extend_from_slice(&original_header.serialize());
    serialized.extend_from_slice(&original_metadata.serialize());
    serialized.extend_from_slice(original_data);
    
    // Парсим обратно
    let config = ParserConfig::default();
    let parser = Parser::new(config);
    let result = parser.parse(&serialized).unwrap();
    
    // Сравниваем
    assert_eq!(result.header.version, original_header.version);
    assert_eq!(result.header.data_size, original_header.data_size);
    assert_eq!(result.header.flags, original_header.flags);
    
    let metadata = result.metadata.unwrap();
    assert_eq!(metadata.content_type, original_metadata.content_type);
    assert_eq!(metadata.encoding, original_metadata.encoding);
    assert_eq!(metadata.compression, original_metadata.compression);
    assert_eq!(metadata.get_property("test"), Some(&"roundtrip".to_string()));
    
    assert_eq!(result.data, original_data);
}

#[test]
fn test_multiple_formats() {
    let config = ParserConfig::default();
    let parser = Parser::new(config);
    
    // Тестируем разные типы содержимого
    for content_type in [
        ContentType::Binary,
        ContentType::Text,
        ContentType::Json,
        ContentType::Xml,
        ContentType::Image,
        ContentType::Audio,
        ContentType::Video,
        ContentType::Archive,
        ContentType::Database,
    ] {
        let test_data = create_test_data_with_content_type(content_type);
        let result = parser.parse(&test_data);
        assert!(result.is_ok(), "Failed to parse content type: {:?}", content_type);
        
        let parsed_result = result.unwrap();
        if let Some(metadata) = &parsed_result.metadata {
            assert_eq!(metadata.content_type, content_type);
        }
    }
}

#[test]
fn test_error_recovery() {
    let config = ParserConfig::builder()
        .allow_partial_parsing(true)
        .build();
    
    let parser = Parser::new(config);
    
    // Создаем данные с ошибками в разных местах
    let mut test_data = create_test_data();
    
    // Повреждаем CRC в заголовке
    test_data[24..28].copy_from_slice(&[0xFF, 0xFF, 0xFF, 0xFF]);
    
    let result = parser.parse(&test_data);
    
    // Должно работать с частичным парсингом
    assert!(result.is_ok());
}

// Вспомогательные функции

fn create_test_data() -> Vec<u8> {
    let mut header = Header::new(1, 100);
    header.set_flag(HeaderFlag::HasMetadata, true);
    
    let mut metadata = Metadata::new(ContentType::Text);
    metadata.encoding = Encoding::Utf8;
    metadata.compression = Compression::None;
    metadata.set_property("test".to_string(), "value".to_string());
    
    header.metadata_size = metadata.size() as u32;
    header.data_size = 50;
    
    let data = b"Hello, World! This is test data.";
    
    let mut result = Vec::new();
    result.extend_from_slice(&header.serialize());
    result.extend_from_slice(&metadata.serialize());
    result.extend_from_slice(data);
    
    result
}

fn create_test_data_with_content_type(content_type: ContentType) -> Vec<u8> {
    let mut header = Header::new(1, 100);
    header.set_flag(HeaderFlag::HasMetadata, true);
    
    let mut metadata = Metadata::new(content_type);
    metadata.encoding = Encoding::Utf8;
    metadata.compression = Compression::None;
    
    header.metadata_size = metadata.size() as u32;
    header.data_size = 50;
    
    let data = match content_type {
        ContentType::Json => b"{\"message\": \"Hello, World!\"}",
        ContentType::Xml => b"<message>Hello, World!</message>",
        ContentType::Text => b"Hello, World!",
        _ => b"Binary data content",
    };
    
    let mut result = Vec::new();
    result.extend_from_slice(&header.serialize());
    result.extend_from_slice(&metadata.serialize());
    result.extend_from_slice(data);
    
    result
}

fn create_large_test_data(size: usize) -> Vec<u8> {
    let mut header = Header::new(1, size as u32);
    header.set_flag(HeaderFlag::HasMetadata, true);
    
    let mut metadata = Metadata::new(ContentType::Binary);
    metadata.encoding = Encoding::Utf8;
    metadata.compression = Compression::None;
    
    header.metadata_size = metadata.size() as u32;
    header.data_size = size as u32;
    
    let data = vec![0x42u8; size]; // Заполняем данными
    
    let mut result = Vec::new();
    result.extend_from_slice(&header.serialize());
    result.extend_from_slice(&metadata.serialize());
    result.extend_from_slice(&data);
    
    result
}
