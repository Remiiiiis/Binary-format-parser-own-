//! Продвинутый пример использования парсера

use binary_format_parser::{
    Parser, ParserConfig, ValidationLevel, ParseOptions,
    format::{Header, Metadata, ContentType, Encoding, Compression, DataValue, DataBlock, BlockType},
    format::header::HeaderFlag,
    error::ParserError,
};
use std::collections::HashMap;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Создаем конфигурацию для строгой валидации
    let config = ParserConfig::builder()
        .validation_level(ValidationLevel::Strict)
        .crc_validation(true)
        .allow_partial_parsing(false)
        .max_file_size(10 * 1024 * 1024) // 10 MB
        .build();

    let parser = Parser::new(config);

    // Создаем сложный пример данных
    let data = create_advanced_example_data();

    println!("Парсинг сложного примера ({} байт)...", data.len());

    // Опции парсинга
    let options = ParseOptions::new()
        .ignore_crc_errors(false)
        .max_nesting_depth(10);

    // Парсим данные
    match parser.parse_with_options(&data, options) {
        Ok(result) => {
            println!("✅ Парсинг успешен!");
            analyze_result(&result);
        }
        Err(e) => {
            println!("❌ Ошибка парсинга: {}", e);
            handle_parsing_error(&e);
        }
    }

    // Демонстрация работы с ошибками
    demonstrate_error_handling();

    Ok(())
}

fn create_advanced_example_data() -> Vec<u8> {
    // Создаем заголовок с множеством флагов
    let mut header = Header::new(2, 200);
    header.set_flag(HeaderFlag::HasMetadata, true);
    header.set_flag(HeaderFlag::HasIndex, true);
    header.set_flag(HeaderFlag::IntegrityCheck, true);

    // Создаем богатые метаданные
    let mut metadata = Metadata::new(ContentType::Json);
    metadata.encoding = Encoding::Utf8;
    metadata.compression = Compression::Gzip;
    metadata.set_property("title".to_string(), "Advanced Example".to_string());
    metadata.set_property("description".to_string(), "Complex binary format example".to_string());
    metadata.set_property("tags".to_string(), "parser,example,advanced".to_string());
    metadata.set_property("version".to_string(), "2.0".to_string());
    metadata.set_property("created".to_string(), "2024-01-01".to_string());

    // Обновляем размеры
    header.metadata_size = metadata.size() as u32;
    header.data_size = 150;

    // Создаем JSON данные
    let json_data = r#"{"message": "Hello, World!", "numbers": [1, 2, 3, 4, 5], "nested": {"key": "value"}}"#;

    // Объединяем все
    let mut result = Vec::new();
    result.extend_from_slice(&header.serialize());
    result.extend_from_slice(&metadata.serialize());
    result.extend_from_slice(json_data.as_bytes());

    result
}

fn analyze_result(result: &binary_format_parser::format::ParseResult) {
    println!("\n📊 Анализ результата:");
    
    // Анализ заголовка
    println!("  Заголовок:");
    println!("    Версия формата: {}", result.header.version);
    println!("    Флаги: 0x{:08x}", result.header.flags);
    
    let flags = parse_header_flags(result.header.flags);
    println!("    Активные флаги:");
    for flag in flags {
        println!("      - {}", flag);
    }

    // Анализ метаданных
    if let Some(ref metadata) = result.metadata {
        println!("  Метаданные:");
        println!("    Тип: {}", metadata.content_type);
        println!("    Кодировка: {}", metadata.encoding);
        println!("    Сжатие: {}", metadata.compression);
        println!("    Количество свойств: {}", metadata.properties.len());
        
        // Группируем свойства по типам
        let mut property_types = HashMap::new();
        for (key, value) in &metadata.properties {
            let type_name = classify_property_value(value);
            property_types.entry(type_name).or_insert_with(Vec::new).push(key);
        }
        
        println!("    Группы свойств:");
        for (type_name, keys) in property_types {
            println!("      {}: {}", type_name, keys.join(", "));
        }
    }

    // Анализ данных
    println!("  Данные:");
    println!("    Размер: {} байт", result.data.len());
    
    // Пытаемся определить тип данных
    if let Ok(json_str) = std::str::from_utf8(&result.data) {
        println!("    Тип: JSON");
        if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(json_str) {
            println!("    Структура: {}", analyze_json_structure(&parsed));
        }
    } else {
        println!("    Тип: Бинарные данные");
        println!("    Entropy: {:.2}", calculate_entropy(&result.data));
    }

    // Статистика производительности
    println!("  Производительность:");
    println!("    Время парсинга: {} мс", result.stats.parse_time_ms);
    println!("    Скорость: {:.2} MB/s", 
        result.data.len() as f64 / result.stats.parse_time_ms as f64 / 1000.0);
}

fn parse_header_flags(flags: u32) -> Vec<String> {
    let mut result = Vec::new();
    
    if flags & HeaderFlag::Compression as u32 != 0 {
        result.push("Compression".to_string());
    }
    if flags & HeaderFlag::Encryption as u32 != 0 {
        result.push("Encryption".to_string());
    }
    if flags & HeaderFlag::HasMetadata as u32 != 0 {
        result.push("HasMetadata".to_string());
    }
    if flags & HeaderFlag::HasIndex as u32 != 0 {
        result.push("HasIndex".to_string());
    }
    if flags & HeaderFlag::HasBackup as u32 != 0 {
        result.push("HasBackup".to_string());
    }
    if flags & HeaderFlag::IntegrityCheck as u32 != 0 {
        result.push("IntegrityCheck".to_string());
    }
    
    result
}

fn classify_property_value(value: &str) -> &'static str {
    if value.parse::<i64>().is_ok() || value.parse::<f64>().is_ok() {
        "Числовые"
    } else if value.contains('@') && value.contains('.') {
        "Email"
    } else if value.len() == 10 && value.chars().all(|c| c.is_ascii_digit()) {
        "Дата"
    } else if value.contains(',') {
        "Список"
    } else {
        "Текстовые"
    }
}

fn analyze_json_structure(value: &serde_json::Value) -> String {
    match value {
        serde_json::Value::Object(map) => {
            format!("Объект с {} полями", map.len())
        }
        serde_json::Value::Array(arr) => {
            format!("Массив из {} элементов", arr.len())
        }
        serde_json::Value::String(s) => {
            format!("Строка длиной {}", s.len())
        }
        serde_json::Value::Number(_) => "Число".to_string(),
        serde_json::Value::Bool(_) => "Булево значение".to_string(),
        serde_json::Value::Null => "Null".to_string(),
    }
}

fn calculate_entropy(data: &[u8]) -> f64 {
    if data.is_empty() {
        return 0.0;
    }

    let mut frequencies = [0u32; 256];
    for &byte in data {
        frequencies[byte as usize] += 1;
    }

    let mut entropy = 0.0;
    let data_len = data.len() as f64;
    
    for &freq in &frequencies {
        if freq > 0 {
            let probability = freq as f64 / data_len;
            entropy -= probability * probability.log2();
        }
    }
    
    entropy
}

fn handle_parsing_error(error: &ParserError) {
    println!("\n🔍 Анализ ошибки:");
    
    match error {
        ParserError::Parsing(e) => {
            println!("  Тип: Ошибка парсинга");
            if let Some(pos) = e.position() {
                println!("  Позиция: {}", pos);
            }
            println!("  Критическая: {}", e.is_critical());
        }
        ParserError::Validation(e) => {
            println!("  Тип: Ошибка валидации");
            println!("  Категория: {}", e.category());
            if let Some(pos) = e.position() {
                println!("  Позиция: {}", pos);
            }
        }
        ParserError::Crc(e) => {
            println!("  Тип: Ошибка CRC");
            println!("  Категория: {}", e.category());
            if let Some(expected) = e.expected_crc() {
                println!("  Ожидалось: 0x{:08x}", expected);
            }
            if let Some(actual) = e.actual_crc() {
                println!("  Получено: 0x{:08x}", actual);
            }
            println!("  Восстановимая: {}", e.is_recoverable());
        }
        ParserError::UnsupportedVersion { version } => {
            println!("  Тип: Неподдерживаемая версия");
            println!("  Версия: {}", version);
        }
        ParserError::SizeExceeded { size, max_size } => {
            println!("  Тип: Превышен размер");
            println!("  Размер: {} байт", size);
            println!("  Максимум: {} байт", max_size);
        }
        _ => {
            println!("  Тип: Другая ошибка");
        }
    }
}

fn demonstrate_error_handling() {
    println!("\n🧪 Демонстрация обработки ошибок:");
    
    let config = ParserConfig::default();
    let parser = Parser::new(config);
    
    // Тестируем различные типы ошибок
    let test_cases = vec![
        ("Пустые данные", vec![]),
        ("Недостаточно данных", vec![0x42, 0x46, 0x4D, 0x54]), // "BFMT"
        ("Неправильная сигнатура", vec![0x00, 0x00, 0x00, 0x00]),
    ];
    
    for (description, data) in test_cases {
        println!("  Тест: {}", description);
        match parser.parse(&data) {
            Ok(_) => println!("    ✅ Неожиданный успех"),
            Err(e) => {
                println!("    ❌ Ожидаемая ошибка: {}", e.error_code());
                if e.is_critical() {
                    println!("      Критическая ошибка");
                }
            }
        }
    }
}
