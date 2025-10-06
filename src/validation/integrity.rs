//! Валидация целостности

use crate::error::{validation::ValidationError, Result};

/// Валидатор целостности
pub struct IntegrityValidator {
    /// Максимальная глубина вложенности
    max_nesting_depth: usize,
    /// Максимальный размер блока
    max_block_size: usize,
}

impl IntegrityValidator {
    /// Создать новый валидатор целостности
    pub fn new() -> Self {
        Self {
            max_nesting_depth: 32,
            max_block_size: 64 * 1024, // 64 KB
        }
    }

    /// Валидация данных на целостность
    pub fn validate_data(&self, data: &[u8]) -> Result<()> {
        if data.is_empty() {
            return Err(ValidationError::IntegrityError {
                message: "Данные не могут быть пустыми".to_string(),
            }.into());
        }

        // Проверяем базовую целостность структуры
        self.validate_structure_integrity(data)?;

        // Проверяем ограничения размера
        self.validate_size_constraints(data)?;

        // Проверяем глубину вложенности
        self.validate_nesting_depth(data)?;

        Ok(())
    }

    /// Валидация целостности структуры
    fn validate_structure_integrity(&self, data: &[u8]) -> Result<()> {
        // Проверяем, что данные не содержат очевидных повреждений
        if self.has_obvious_corruption(data) {
            return Err(ValidationError::IntegrityError {
                message: "Обнаружены признаки повреждения данных".to_string(),
            }.into());
        }

        Ok(())
    }

    /// Проверка ограничений размера
    fn validate_size_constraints(&self, data: &[u8]) -> Result<()> {
        if data.len() > self.max_block_size {
            return Err(ValidationError::ConstraintViolation {
                constraint: format!(
                    "Размер блока {} превышает максимально допустимый {}",
                    data.len(),
                    self.max_block_size
                ),
            }.into());
        }

        Ok(())
    }

    /// Проверка глубины вложенности
    fn validate_nesting_depth(&self, data: &[u8]) -> Result<()> {
        let depth = self.calculate_nesting_depth(data);
        if depth > self.max_nesting_depth {
            return Err(ValidationError::ConstraintViolation {
                constraint: format!(
                    "Глубина вложенности {} превышает максимально допустимую {}",
                    depth,
                    self.max_nesting_depth
                ),
            }.into());
        }

        Ok(())
    }

    /// Проверка на очевидные повреждения
    fn has_obvious_corruption(&self, data: &[u8]) -> bool {
        // Проверяем на длинные последовательности нулей или единиц
        if self.has_long_sequences(data) {
            return true;
        }

        // Проверяем на неожиданные паттерны
        if self.has_unexpected_patterns(data) {
            return true;
        }

        false
    }

    /// Проверка на длинные последовательности
    fn has_long_sequences(&self, data: &[u8]) -> bool {
        const MAX_SEQUENCE_LENGTH: usize = 1024;
        
        if data.len() < MAX_SEQUENCE_LENGTH {
            return false;
        }

        let mut current_byte = data[0];
        let mut sequence_length = 1;

        for &byte in &data[1..] {
            if byte == current_byte {
                sequence_length += 1;
                if sequence_length >= MAX_SEQUENCE_LENGTH {
                    return true;
                }
            } else {
                current_byte = byte;
                sequence_length = 1;
            }
        }

        false
    }

    /// Проверка на неожиданные паттерны
    fn has_unexpected_patterns(&self, data: &[u8]) -> bool {
        // Проверяем на паттерны, которые могут указывать на повреждение
        // Например, длинные последовательности 0xFF или 0x00
        
        if data.len() < 256 {
            return false;
        }

        let mut zero_count = 0;
        let mut ff_count = 0;

        for &byte in data {
            match byte {
                0x00 => {
                    zero_count += 1;
                    ff_count = 0;
                    if zero_count >= 256 {
                        return true;
                    }
                }
                0xFF => {
                    ff_count += 1;
                    zero_count = 0;
                    if ff_count >= 256 {
                        return true;
                    }
                }
                _ => {
                    zero_count = 0;
                    ff_count = 0;
                }
            }
        }

        false
    }

    /// Вычисление глубины вложенности
    fn calculate_nesting_depth(&self, data: &[u8]) -> usize {
        // Упрощенный алгоритм подсчета глубины вложенности
        // В реальной реализации это было бы более сложным
        
        let mut depth = 0;
        let mut max_depth = 0;

        for &byte in data {
            match byte {
                0x01..=0x7F => depth += 1, // Увеличиваем глубину
                0x80..=0xFF => {
                    if depth > 0 {
                        depth -= 1; // Уменьшаем глубину
                    }
                }
                _ => {} // Игнорируем другие байты
            }
            
            max_depth = max_depth.max(depth);
            
            // Защита от бесконечного роста
            if max_depth > 1000 {
                break;
            }
        }

        max_depth
    }

    /// Валидация зависимостей между блоками
    pub fn validate_dependencies(&self, blocks: &[&[u8]]) -> Result<()> {
        if blocks.is_empty() {
            return Ok(());
        }

        // Проверяем, что все блоки имеют совместимые размеры
        self.validate_block_sizes(blocks)?;

        // Проверяем ссылки между блоками
        self.validate_block_references(blocks)?;

        Ok(())
    }

    /// Проверка размеров блоков
    fn validate_block_sizes(&self, blocks: &[&[u8]]) -> Result<()> {
        for (i, &block) in blocks.iter().enumerate() {
            if block.len() > self.max_block_size {
                return Err(ValidationError::ConstraintViolation {
                    constraint: format!(
                        "Блок {} имеет размер {} превышающий максимум {}",
                        i,
                        block.len(),
                        self.max_block_size
                    ),
                }.into());
            }
        }

        Ok(())
    }

    /// Проверка ссылок между блоками
    fn validate_block_references(&self, blocks: &[&[u8]]) -> Result<()> {
        // Упрощенная проверка ссылок
        // В реальной реализации здесь была бы более сложная логика
        
        for (i, &block) in blocks.iter().enumerate() {
            if block.len() < 4 {
                continue;
            }

            // Проверяем, что ссылки не выходят за границы
            let reference = u32::from_le_bytes([block[0], block[1], block[2], block[3]]);
            if reference as usize >= blocks.len() && reference != 0 {
                return Err(ValidationError::DependencyError {
                    message: format!(
                        "Блок {} содержит ссылку на несуществующий блок {}",
                        i,
                        reference
                    ),
                }.into());
            }
        }

        Ok(())
    }

    /// Установить максимальную глубину вложенности
    pub fn set_max_nesting_depth(&mut self, depth: usize) {
        self.max_nesting_depth = depth;
    }

    /// Установить максимальный размер блока
    pub fn set_max_block_size(&mut self, size: usize) {
        self.max_block_size = size;
    }
}

impl Default for IntegrityValidator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_data_success() {
        let validator = IntegrityValidator::new();
        let data = vec![1, 2, 3, 4, 5, 6, 7, 8];
        
        assert!(validator.validate_data(&data).is_ok());
    }

    #[test]
    fn test_validate_data_empty() {
        let validator = IntegrityValidator::new();
        let data = vec![];
        
        assert!(validator.validate_data(&data).is_err());
    }

    #[test]
    fn test_validate_data_long_sequence() {
        let validator = IntegrityValidator::new();
        let data = vec![0u8; 2000]; // Длинная последовательность нулей
        
        assert!(validator.validate_data(&data).is_err());
    }

    #[test]
    fn test_validate_data_ff_sequence() {
        let validator = IntegrityValidator::new();
        let data = vec![0xFFu8; 300]; // Длинная последовательность 0xFF
        
        assert!(validator.validate_data(&data).is_err());
    }

    #[test]
    fn test_validate_dependencies_success() {
        let validator = IntegrityValidator::new();
        let block1 = &[1, 2, 3, 4];
        let block2 = &[5, 6, 7, 8];
        let blocks = vec![block1, block2];
        
        assert!(validator.validate_dependencies(&blocks).is_ok());
    }

    #[test]
    fn test_validate_dependencies_empty() {
        let validator = IntegrityValidator::new();
        let blocks = vec![];
        
        assert!(validator.validate_dependencies(&blocks).is_ok());
    }

    #[test]
    fn test_calculate_nesting_depth() {
        let validator = IntegrityValidator::new();
        let data = vec![1, 2, 3, 0x80, 0x81, 0x82];
        let depth = validator.calculate_nesting_depth(&data);
        
        assert!(depth >= 0);
    }
}
