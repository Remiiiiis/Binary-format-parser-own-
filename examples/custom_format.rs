//! Пример создания собственного формата

use binary_format_parser::{
    Parser, ParserConfig, ValidationLevel,
    format::{Header, Metadata, ContentType, Encoding, Compression},
    format::header::HeaderFlag,
    format::types::{DataValue, DataType},
    error::ParserError,
};
use std::collections::HashMap;

/// Кастомный формат для хранения конфигурационных данных
struct ConfigFormat {
    version: u32,
    sections: HashMap<String, ConfigSection>,
}

#[derive(Debug, Clone)]
struct ConfigSection {
    name: String,
    settings: HashMap<String, ConfigValue>,
}

#[derive(Debug, Clone)]
enum ConfigValue {
    String(String),
    Integer(i64),
    Float(f64),
    Boolean(bool),
    Array(Vec<ConfigValue>),
}

impl ConfigFormat {
    fn new() -> Self {
        Self {
            version: 1,
            sections: HashMap::new(),
        }
    }

    fn add_section(&mut self, name: String, section: ConfigSection) {
        self.sections.insert(name, section);
    }

    fn to_binary(&self) -> Result<Vec<u8>, ParserError> {
        let mut data = Vec::new();
        
        // Создаем заголовок
        let mut header = Header::new(self.version, 0);
        header.set_flag(HeaderFlag::HasMetadata, true);
        
        // Создаем метаданные
        let mut metadata = Metadata::new(ContentType::Custom);
        metadata.set_property("format_type".to_string(), "config".to_string());
        metadata.set_property("version".to_string(), self.version.to_string());
        
        // Сериализуем конфигурацию
        let config_data = self.serialize_config()?;
        
        // Обновляем размеры
        header.metadata_size = metadata.size() as u32;
        header.data_size = config_data.len() as u32;
        
        // Объединяем все
        data.extend_from_slice(&header.serialize());
        data.extend_from_slice(&metadata.serialize());
        data.extend_from_slice(&config_data);
        
        Ok(data)
    }

    fn serialize_config(&self) -> Result<Vec<u8>, ParserError> {
        let mut data = Vec::new();
        
        // Записываем количество секций
        data.extend_from_slice(&(self.sections.len() as u32).to_le_bytes());
        
        for (section_name, section) in &self.sections {
            // Записываем имя секции
            let name_bytes = section_name.as_bytes();
            data.extend_from_slice(&(name_bytes.len() as u32).to_le_bytes());
            data.extend_from_slice(name_bytes);
            
            // Записываем количество настроек
            data.extend_from_slice(&(section.settings.len() as u32).to_le_bytes());
            
            for (key, value) in &section.settings {
                // Записываем ключ
                let key_bytes = key.as_bytes();
                data.extend_from_slice(&(key_bytes.len() as u32).to_le_bytes());
                data.extend_from_slice(key_bytes);
                
                // Записываем значение
                let value_data = self.serialize_value(value)?;
                data.extend_from_slice(&value_data);
            }
        }
        
        Ok(data)
    }

    fn serialize_value(&self, value: &ConfigValue) -> Result<Vec<u8>, ParserError> {
        let mut data = Vec::new();
        
        match value {
            ConfigValue::String(s) => {
                data.push(0); // Тип: строка
                data.extend_from_slice(&(s.len() as u32).to_le_bytes());
                data.extend_from_slice(s.as_bytes());
            }
            ConfigValue::Integer(i) => {
                data.push(1); // Тип: целое число
                data.extend_from_slice(&(*i as u64).to_le_bytes());
            }
            ConfigValue::Float(f) => {
                data.push(2); // Тип: число с плавающей точкой
                data.extend_from_slice(&f.to_le_bytes());
            }
            ConfigValue::Boolean(b) => {
                data.push(3); // Тип: булево значение
                data.push(if *b { 1 } else { 0 });
            }
            ConfigValue::Array(arr) => {
                data.push(4); // Тип: массив
                data.extend_from_slice(&(arr.len() as u32).to_le_bytes());
                for item in arr {
                    let item_data = self.serialize_value(item)?;
                    data.extend_from_slice(&item_data);
                }
            }
        }
        
        Ok(data)
    }

    fn from_binary(data: &[u8]) -> Result<Self, ParserError> {
        let config = ParserConfig::default();
        let parser = Parser::new(config);
        
        let result = parser.parse(data)?;
        
        // Проверяем тип формата
        if let Some(metadata) = &result.metadata {
            if metadata.get_property("format_type") != Some(&"config".to_string()) {
                return Err(ParserError::Validation(
                    binary_format_parser::error::validation::ValidationError::FormatError {
                        position: 0,
                        message: "Неверный тип формата".to_string(),
                    }
                ));
            }
        }
        
        // Парсим конфигурацию
        let config_format = Self::deserialize_config(&result.data)?;
        Ok(config_format)
    }

    fn deserialize_config(data: &[u8]) -> Result<Self, ParserError> {
        let mut pos = 0;
        
        // Читаем количество секций
        if data.len() < 4 {
            return Err(ParserError::Parsing(
                binary_format_parser::error::parser::ParsingError::InsufficientData {
                    required: 4,
                    available: data.len(),
                }
            ));
        }
        
        let section_count = u32::from_le_bytes([data[0], data[1], data[2], data[3]]) as usize;
        pos += 4;
        
        let mut sections = HashMap::new();
        
        for _ in 0..section_count {
            // Читаем имя секции
            let (section_name, new_pos) = Self::read_string(&data[pos..])?;
            pos = new_pos;
            
            // Читаем количество настроек
            if data.len() < pos + 4 {
                return Err(ParserError::Parsing(
                    binary_format_parser::error::parser::ParsingError::InsufficientData {
                        required: pos + 4,
                        available: data.len(),
                    }
                ));
            }
            
            let setting_count = u32::from_le_bytes([
                data[pos], data[pos + 1], data[pos + 2], data[pos + 3]
            ]) as usize;
            pos += 4;
            
            let mut settings = HashMap::new();
            
            for _ in 0..setting_count {
                // Читаем ключ
                let (key, new_pos) = Self::read_string(&data[pos..])?;
                pos = new_pos;
                
                // Читаем значение
                let (value, new_pos) = Self::read_value(&data[pos..])?;
                pos = new_pos;
                
                settings.insert(key, value);
            }
            
            let section = ConfigSection {
                name: section_name.clone(),
                settings,
            };
            
            sections.insert(section_name, section);
        }
        
        Ok(Self {
            version: 1,
            sections,
        })
    }

    fn read_string(data: &[u8]) -> Result<(String, usize), ParserError> {
        if data.len() < 4 {
            return Err(ParserError::Parsing(
                binary_format_parser::error::parser::ParsingError::InsufficientData {
                    required: 4,
                    available: data.len(),
                }
            ));
        }
        
        let length = u32::from_le_bytes([data[0], data[1], data[2], data[3]]) as usize;
        
        if data.len() < 4 + length {
            return Err(ParserError::Parsing(
                binary_format_parser::error::parser::ParsingError::InsufficientData {
                    required: 4 + length,
                    available: data.len(),
                }
            ));
        }
        
        let string = String::from_utf8_lossy(&data[4..4 + length]).to_string();
        Ok((string, 4 + length))
    }

    fn read_value(data: &[u8]) -> Result<(ConfigValue, usize), ParserError> {
        if data.is_empty() {
            return Err(ParserError::Parsing(
                binary_format_parser::error::parser::ParsingError::InsufficientData {
                    required: 1,
                    available: 0,
                }
            ));
        }
        
        let value_type = data[0];
        let mut pos = 1;
        
        match value_type {
            0 => {
                // Строка
                let (string, consumed) = Self::read_string(&data[pos..])?;
                pos += consumed;
                Ok((ConfigValue::String(string), pos))
            }
            1 => {
                // Целое число
                if data.len() < pos + 8 {
                    return Err(ParserError::Parsing(
                        binary_format_parser::error::parser::ParsingError::InsufficientData {
                            required: pos + 8,
                            available: data.len(),
                        }
                    ));
                }
                
                let value = u64::from_le_bytes([
                    data[pos], data[pos + 1], data[pos + 2], data[pos + 3],
                    data[pos + 4], data[pos + 5], data[pos + 6], data[pos + 7],
                ]) as i64;
                pos += 8;
                
                Ok((ConfigValue::Integer(value), pos))
            }
            2 => {
                // Число с плавающей точкой
                if data.len() < pos + 8 {
                    return Err(ParserError::Parsing(
                        binary_format_parser::error::parser::ParsingError::InsufficientData {
                            required: pos + 8,
                            available: data.len(),
                        }
                    ));
                }
                
                let value = f64::from_le_bytes([
                    data[pos], data[pos + 1], data[pos + 2], data[pos + 3],
                    data[pos + 4], data[pos + 5], data[pos + 6], data[pos + 7],
                ]);
                pos += 8;
                
                Ok((ConfigValue::Float(value), pos))
            }
            3 => {
                // Булево значение
                if data.len() < pos + 1 {
                    return Err(ParserError::Parsing(
                        binary_format_parser::error::parser::ParsingError::InsufficientData {
                            required: pos + 1,
                            available: data.len(),
                        }
                    ));
                }
                
                let value = data[pos] != 0;
                pos += 1;
                
                Ok((ConfigValue::Boolean(value), pos))
            }
            4 => {
                // Массив
                if data.len() < pos + 4 {
                    return Err(ParserError::Parsing(
                        binary_format_parser::error::parser::ParsingError::InsufficientData {
                            required: pos + 4,
                            available: data.len(),
                        }
                    ));
                }
                
                let count = u32::from_le_bytes([
                    data[pos], data[pos + 1], data[pos + 2], data[pos + 3]
                ]) as usize;
                pos += 4;
                
                let mut array = Vec::new();
                for _ in 0..count {
                    let (value, consumed) = Self::read_value(&data[pos..])?;
                    pos += consumed;
                    array.push(value);
                }
                
                Ok((ConfigValue::Array(array), pos))
            }
            _ => Err(ParserError::Parsing(
                binary_format_parser::error::parser::ParsingError::InvalidDataType {
                    type_name: format!("unknown_type_{}", value_type),
                    position: 0,
                }
            )),
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🔧 Пример создания собственного формата");
    
    // Создаем конфигурацию
    let mut config = ConfigFormat::new();
    
    // Добавляем секцию с настройками приложения
    let mut app_settings = HashMap::new();
    app_settings.insert("name".to_string(), ConfigValue::String("MyApp".to_string()));
    app_settings.insert("version".to_string(), ConfigValue::String("1.0.0".to_string()));
    app_settings.insert("debug".to_string(), ConfigValue::Boolean(true));
    app_settings.insert("max_connections".to_string(), ConfigValue::Integer(100));
    app_settings.insert("timeout".to_string(), ConfigValue::Float(30.5));
    
    let app_section = ConfigSection {
        name: "app".to_string(),
        settings: app_settings,
    };
    config.add_section("app".to_string(), app_section);
    
    // Добавляем секцию с настройками базы данных
    let mut db_settings = HashMap::new();
    db_settings.insert("host".to_string(), ConfigValue::String("localhost".to_string()));
    db_settings.insert("port".to_string(), ConfigValue::Integer(5432));
    db_settings.insert("ssl".to_string(), ConfigValue::Boolean(true));
    db_settings.insert("timeouts".to_string(), ConfigValue::Array(vec![
        ConfigValue::Integer(5),
        ConfigValue::Integer(10),
        ConfigValue::Integer(30),
    ]));
    
    let db_section = ConfigSection {
        name: "database".to_string(),
        settings: db_settings,
    };
    config.add_section("database".to_string(), db_section);
    
    // Сериализуем в бинарный формат
    println!("📦 Сериализация конфигурации...");
    let binary_data = config.to_binary()?;
    println!("Размер: {} байт", binary_data.len());
    
    // Сохраняем в файл
    std::fs::write("config.bin", &binary_data)?;
    println!("💾 Сохранено в config.bin");
    
    // Загружаем и парсим обратно
    println!("📖 Загрузка и парсинг...");
    let loaded_data = std::fs::read("config.bin")?;
    let loaded_config = ConfigFormat::from_binary(&loaded_data)?;
    
    // Выводим результат
    println!("✅ Конфигурация успешно загружена:");
    for (section_name, section) in &loaded_config.sections {
        println!("  Секция '{}':", section_name);
        for (key, value) in &section.settings {
            println!("    {} = {:?}", key, value);
        }
    }
    
    // Демонстрация валидации
    println!("\n🔍 Тестирование валидации...");
    test_validation();
    
    Ok(())
}

fn test_validation() {
    let config = ParserConfig::builder()
        .validation_level(ValidationLevel::Strict)
        .crc_validation(true)
        .build();
    
    let parser = Parser::new(config);
    
    // Тестируем с правильными данными
    if let Ok(data) = std::fs::read("config.bin") {
        match parser.parse(&data) {
            Ok(result) => {
                println!("✅ Валидация успешна");
                println!("  Заголовок валиден: {}", result.header.is_valid());
                if let Some(metadata) = &result.metadata {
                    println!("  Метаданные валидны: {}", metadata.verify_crc());
                    println!("  Тип формата: {:?}", metadata.get_property("format_type"));
                }
            }
            Err(e) => {
                println!("❌ Ошибка валидации: {}", e);
            }
        }
    }
    
    // Тестируем с поврежденными данными
    let mut corrupted_data = vec![0xFF; 100];
    match parser.parse(&corrupted_data) {
        Ok(_) => println!("⚠️ Неожиданный успех с поврежденными данными"),
        Err(e) => println!("✅ Корректно обнаружена ошибка: {}", e.error_code()),
    }
}
