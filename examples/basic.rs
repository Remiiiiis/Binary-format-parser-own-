//! Базовый пример использования парсера

use binary_format_parser::{
    Parser, ParserConfig, ValidationLevel,
    format::{Header, Metadata, ContentType, Encoding, Compression},
    format::header::HeaderFlag,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Создаем конфигурацию парсера
    let config = ParserConfig::builder()
        .validation_level(ValidationLevel::Standard)
        .crc_validation(true)
        .allow_partial_parsing(false)
        .build();

    let parser = Parser::new(config);

    // Создаем пример данных
    let data = create_example_data();

    println!("Парсинг {} байт данных...", data.len());

    // Парсим данные
    match parser.parse(&data) {
        Ok(result) => {
            println!("✅ Парсинг успешен!");
            println!("Заголовок: {:?}", result.header);
            println!("Метаданные: {:?}", result.metadata);
            println!("Размер данных: {} байт", result.data.len());
            println!("Время парсинга: {} мс", result.stats.parse_time_ms);
        }
        Err(e) => {
            println!("❌ Ошибка парсинга: {}", e);
        }
    }

    Ok(())
}

fn create_example_data() -> Vec<u8> {
    // Создаем заголовок
    let mut header = Header::new(1, 100);
    header.set_flag(HeaderFlag::HasMetadata, true);

    // Создаем метаданные
    let mut metadata = Metadata::new(ContentType::Text);
    metadata.encoding = Encoding::Utf8;
    metadata.compression = Compression::None;
    metadata.set_property("author".to_string(), "Basic Example".to_string());

    // Обновляем размеры
    header.metadata_size = metadata.size() as u32;
    header.data_size = 50;

    // Создаем данные
    let data = b"Hello, World! This is example data.";

    // Объединяем все
    let mut result = Vec::new();
    result.extend_from_slice(&header.serialize());
    result.extend_from_slice(&metadata.serialize());
    result.extend_from_slice(data);

    result
}
