//! Парсеры

pub mod header;
pub mod data;
pub mod metadata;
pub mod utils;

use crate::error::{ParserError, Result};
use crate::format::{Header, Metadata, ParseResult, DataBlock};
use crate::validation::{Validator, ValidationLevel};
use crate::parser::utils::ParseOptions;

/// Основной парсер
pub struct Parser {
    validator: Validator,
    config: crate::ParserConfig,
}

impl Parser {
    /// Создать новый парсер
    pub fn new(config: crate::ParserConfig) -> Self {
        Self {
            validator: Validator::new(config.validation_level),
            config,
        }
    }

    /// Парсинг бинарных данных
    pub fn parse(&self, data: &[u8]) -> Result<ParseResult> {
        self.parse_with_options(data, ParseOptions::default())
    }

    /// Парсинг с кастомными опциями
    pub fn parse_with_options(
        &self,
        data: &[u8],
        options: ParseOptions,
    ) -> Result<ParseResult> {
        if data.is_empty() {
            return Err(ParserError::Parsing(
                crate::error::parser::ParsingError::InsufficientData {
                    required: 1,
                    available: 0,
                }
            ));
        }

        if data.len() > self.config.max_file_size {
            return Err(ParserError::SizeExceeded {
                size: data.len(),
                max_size: self.config.max_file_size,
            });
        }

        let start_time = std::time::Instant::now();
        let mut bytes_parsed = 0;

        // Парсим заголовок
        let header = self.parse_header(data)?;
        bytes_parsed += header.header_size as usize;

        // Валидируем заголовок
        if self.config.validation_level.format_enabled() {
            self.validator.validate_header(&data[0..bytes_parsed])?;
        }

        // Парсим метаданные (если есть)
        let metadata = if header.has_flag(crate::format::header::HeaderFlag::HasMetadata) {
            let metadata_data = &data[bytes_parsed..bytes_parsed + header.metadata_size as usize];
            let metadata = self.parse_metadata(metadata_data)?;
            bytes_parsed += header.metadata_size as usize;
            Some(metadata)
        } else {
            None
        };

        // Парсим основные данные
        let data_start = bytes_parsed;
        let data_end = data_start + header.data_size as usize;
        
        if data_end > data.len() {
            return Err(ParserError::UnexpectedEof { position: data.len() });
        }

        let main_data = data[data_start..data_end].to_vec();
        bytes_parsed += header.data_size as usize;

        // Валидируем данные
        if self.config.validation_level.format_enabled() {
            self.validator.validate_data(&main_data)?;
        }

        // Парсим дополнительные блоки (если есть)
        let mut additional_blocks = Vec::new();
        let remaining_data = &data[bytes_parsed..];
        
        if !remaining_data.is_empty() {
            additional_blocks = self.parse_additional_blocks(remaining_data)?;
        }

        // Проверяем CRC (если включено)
        if self.config.crc_validation && !options.ignore_crc_errors {
            self.validate_crc(data, &header)?;
        }

        let parse_time = start_time.elapsed();

        let mut result = ParseResult::new(header);
        result.metadata = metadata;
        result.data = main_data;
        result.additional_blocks = additional_blocks;
        result.stats = crate::format::ParseStats {
            parse_time_ms: parse_time.as_millis() as u64,
            bytes_parsed,
            error_count: 0,
            warning_count: 0,
        };

        Ok(result)
    }

    /// Парсинг заголовка
    fn parse_header(&self, data: &[u8]) -> Result<Header> {
        use crate::parser::header::parse_header;
        
        match parse_header(data) {
            Ok((remaining, header)) => {
                // Проверяем, что заголовок валиден
                if !header.is_valid() {
                    return Err(ParserError::Validation(
                        crate::error::validation::ValidationError::FormatError {
                            position: 0,
                            message: "Некорректный заголовок".to_string(),
                        }
                    ));
                }
                
                Ok(header)
            }
            Err(e) => Err(ParserError::Parsing(e)),
        }
    }

    /// Парсинг метаданных
    fn parse_metadata(&self, data: &[u8]) -> Result<Metadata> {
        use crate::parser::metadata::parse_metadata;
        
        match parse_metadata(data) {
            Ok((remaining, metadata)) => {
                // Проверяем, что метаданные валидны
                if !metadata.verify_crc() {
                    return Err(ParserError::Validation(
                        crate::error::validation::ValidationError::MetadataError {
                            position: 0,
                            message: "Некорректные метаданные".to_string(),
                        }
                    ));
                }
                
                Ok(metadata)
            }
            Err(e) => Err(ParserError::Parsing(e)),
        }
    }

    /// Парсинг дополнительных блоков
    fn parse_additional_blocks(&self, data: &[u8]) -> Result<Vec<DataBlock>> {
        use crate::parser::data::parse_data_blocks;
        
        match parse_data_blocks(data) {
            Ok((remaining, blocks)) => Ok(blocks),
            Err(e) => {
                if self.config.allow_partial_parsing {
                    // Возвращаем частично распарсенные блоки
                    Ok(vec![])
                } else {
                    Err(ParserError::Parsing(e))
                }
            }
        }
    }

    /// Валидация CRC
    fn validate_crc(&self, data: &[u8], header: &Header) -> Result<()> {
        // Вычисляем CRC для всех данных кроме CRC поля заголовка
        let crc_data = &data[0..24]; // Заголовок без CRC
        let crc_data = [crc_data, &data[28..]].concat(); // Пропускаем CRC поле
        
        self.validator.validate_crc(&crc_data, header.header_crc)?;
        Ok(())
    }

    /// Получить конфигурацию парсера
    pub fn config(&self) -> &crate::ParserConfig {
        &self.config
    }

    /// Установить уровень валидации
    pub fn set_validation_level(&mut self, level: ValidationLevel) {
        self.config.validation_level = level;
        self.validator.set_level(level);
    }
}
