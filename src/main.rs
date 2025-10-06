//! Пример использования парсера бинарного формата

use binary_format_parser::{
    Parser, ParserConfig, ValidationLevel, ParseOptions,
    error::ParserError,
};
use std::env;
use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    env_logger::init();

    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Использование: {} <файл>", args[0]);
        eprintln!("Примеры:");
        eprintln!("  {} example.bin", args[0]);
        eprintln!("  {} --create-example", args[0]);
        return Ok(());
    }

    if args.contains(&"--create-example".to_string()) {
        create_example_file()?;
        println!("Создан пример файла: example.bin");
        return Ok(());
    }

    let filename = &args[1];
    let data = fs::read(filename)?;
    
    println!("Парсинг файла: {}", filename);
    println!("Размер файла: {} байт", data.len());

    // Создаем конфигурацию парсера
    let config = ParserConfig::builder()
        .validation_level(ValidationLevel::Strict)
        .crc_validation(true)
        .allow_partial_parsing(false)
        .max_file_size(100 * 1024 * 1024) // 100 MB
        .build();

    let parser = Parser::new(config);

    // Парсим файл
    match parser.parse(&data) {
        Ok(result) => {
            println!("\n✅ Парсинг успешен!");
            print_parse_result(&result);
        }
        Err(e) => {
            println!("\n❌ Ошибка парсинга: {}", e);
            print_error_details(&e);
        }
    }

    Ok(())
}

fn create_example_file() -> Result<(), Box<dyn std::error::Error>> {
    use binary_format_parser::format::{
        Header, Metadata, ContentType, Encoding, Compression,
        header::HeaderFlag,
    };

    // Создаем заголовок
    let mut header = Header::new(1, 1024);
    header.set_flag(HeaderFlag::HasMetadata, true);
    header.set_flag(HeaderFlag::Compression, false);

    // Создаем метаданные
    let mut metadata = Metadata::new(ContentType::Text);
    metadata.encoding = Encoding::Utf8;
    metadata.compression = Compression::None;
    metadata.set_property("author".to_string(), "Example Creator".to_string());
    metadata.set_property("version".to_string(), "1.0".to_string());

    // Создаем данные
    let data = b"Hello, World! This is example data for binary format parser.";

    // Обновляем размеры в заголовке
    header.metadata_size = metadata.size() as u32;
    header.data_size = data.len() as u32;

    // Сериализуем все компоненты
    let header_bytes = header.serialize();
    let metadata_bytes = metadata.serialize();
    let data_bytes = data.to_vec();

    // Объединяем все в один файл
    let mut file_data = Vec::new();
    file_data.extend_from_slice(&header_bytes);
    file_data.extend_from_slice(&metadata_bytes);
    file_data.extend_from_slice(&data_bytes);

    // Записываем файл
    fs::write("example.bin", &file_data)?;

    Ok(())
}

fn print_parse_result(result: &binary_format_parser::format::ParseResult) {
    println!("\n📊 Результат парсинга:");
    println!("  Заголовок:");
    println!("    Сигнатура: {:?}", result.header.signature);
    println!("    Версия: {}", result.header.version);
    println!("    Размер заголовка: {} байт", result.header.header_size);
    println!("    Размер метаданных: {} байт", result.header.metadata_size);
    println!("    Размер данных: {} байт", result.header.data_size);
    println!("    Временная метка: {}", result.header.timestamp);

    if let Some(ref metadata) = result.metadata {
        println!("  Метаданные:");
        println!("    Тип содержимого: {}", metadata.content_type);
        println!("    Кодировка: {}", metadata.encoding);
        println!("    Сжатие: {}", metadata.compression);
        println!("    Свойства:");
        for (key, value) in &metadata.properties {
            println!("      {}: {}", key, value);
        }
    }

    println!("  Данные:");
    println!("    Размер: {} байт", result.data.len());
    println!("    Предварительный просмотр: {}", 
        String::from_utf8_lossy(&result.data[..result.data.len().min(50)]));

    println!("  Статистика:");
    println!("    Время парсинга: {} мс", result.stats.parse_time_ms);
    println!("    Обработано байт: {}", result.stats.bytes_parsed);
    println!("    Количество ошибок: {}", result.stats.error_count);
    println!("    Количество предупреждений: {}", result.stats.warning_count);
}

fn print_error_details(error: &ParserError) {
    println!("\n🔍 Детали ошибки:");
    println!("  Тип: {}", error.error_code());
    println!("  Критическая: {}", error.is_critical());
    
    if let Some(pos) = error.position() {
        println!("  Позиция: {}", pos);
    }

    match error {
        ParserError::Parsing(e) => {
            println!("  Категория: Ошибка парсинга");
            if let Some(pos) = e.position() {
                println!("  Позиция: {}", pos);
            }
        }
        ParserError::Validation(e) => {
            println!("  Категория: Ошибка валидации");
            println!("  Подкатегория: {}", e.category());
        }
        ParserError::Crc(e) => {
            println!("  Категория: Ошибка CRC");
            if let Some(expected) = e.expected_crc() {
                println!("  Ожидалось: 0x{:08x}", expected);
            }
            if let Some(actual) = e.actual_crc() {
                println!("  Получено: 0x{:08x}", actual);
            }
        }
        ParserError::UnsupportedVersion { version } => {
            println!("  Неподдерживаемая версия: {}", version);
        }
        ParserError::SizeExceeded { size, max_size } => {
            println!("  Размер файла: {} байт", size);
            println!("  Максимальный размер: {} байт", max_size);
        }
        _ => {}
    }
}
