//! Типы данных

use crate::error::Result;
use serde::{Deserialize, Serialize};
use std::fmt;

/// Тип данных
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum DataType {
    /// 8-битное целое число
    U8 = 0,
    /// 16-битное целое число
    U16 = 1,
    /// 32-битное целое число
    U32 = 2,
    /// 64-битное целое число
    U64 = 3,
    /// 32-битное число с плавающей точкой
    F32 = 4,
    /// 64-битное число с плавающей точкой
    F64 = 5,
    /// Строка
    String = 6,
    /// Бинарные данные
    Bytes = 7,
    /// Массив
    Array = 8,
    /// Словарь
    Map = 9,
    /// Булев тип
    Bool = 10,
    /// Null значение
    Null = 11,
}

impl DataType {
    /// Получить размер типа в байтах (если фиксированный)
    pub fn size(&self) -> Option<usize> {
        match self {
            DataType::U8 => Some(1),
            DataType::U16 => Some(2),
            DataType::U32 => Some(4),
            DataType::U64 => Some(8),
            DataType::F32 => Some(4),
            DataType::F64 => Some(8),
            DataType::Bool => Some(1),
            DataType::Null => Some(0),
            _ => None, // Переменный размер
        }
    }

    /// Проверить, является ли тип числовым
    pub fn is_numeric(&self) -> bool {
        matches!(self, DataType::U8 | DataType::U16 | DataType::U32 | DataType::U64 | DataType::F32 | DataType::F64)
    }

    /// Проверить, является ли тип целочисленным
    pub fn is_integer(&self) -> bool {
        matches!(self, DataType::U8 | DataType::U16 | DataType::U32 | DataType::U64)
    }

    /// Проверить, является ли тип с плавающей точкой
    pub fn is_float(&self) -> bool {
        matches!(self, DataType::F32 | DataType::F64)
    }

    /// Преобразовать из u8
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(DataType::U8),
            1 => Some(DataType::U16),
            2 => Some(DataType::U32),
            3 => Some(DataType::U64),
            4 => Some(DataType::F32),
            5 => Some(DataType::F64),
            6 => Some(DataType::String),
            7 => Some(DataType::Bytes),
            8 => Some(DataType::Array),
            9 => Some(DataType::Map),
            10 => Some(DataType::Bool),
            11 => Some(DataType::Null),
            _ => None,
        }
    }
}

impl fmt::Display for DataType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DataType::U8 => write!(f, "u8"),
            DataType::U16 => write!(f, "u16"),
            DataType::U32 => write!(f, "u32"),
            DataType::U64 => write!(f, "u64"),
            DataType::F32 => write!(f, "f32"),
            DataType::F64 => write!(f, "f64"),
            DataType::String => write!(f, "string"),
            DataType::Bytes => write!(f, "bytes"),
            DataType::Array => write!(f, "array"),
            DataType::Map => write!(f, "map"),
            DataType::Bool => write!(f, "bool"),
            DataType::Null => write!(f, "null"),
        }
    }
}

/// Значение данных
#[derive(Debug, Clone, PartialEq)]
pub enum DataValue {
    /// 8-битное целое число
    U8(u8),
    /// 16-битное целое число
    U16(u16),
    /// 32-битное целое число
    U32(u32),
    /// 64-битное целое число
    U64(u64),
    /// 32-битное число с плавающей точкой
    F32(f32),
    /// 64-битное число с плавающей точкой
    F64(f64),
    /// Строка
    String(String),
    /// Бинарные данные
    Bytes(Vec<u8>),
    /// Массив
    Array(Vec<DataValue>),
    /// Словарь
    Map(std::collections::HashMap<String, DataValue>),
    /// Булев тип
    Bool(bool),
    /// Null значение
    Null,
}

impl DataValue {
    /// Получить тип значения
    pub fn data_type(&self) -> DataType {
        match self {
            DataValue::U8(_) => DataType::U8,
            DataValue::U16(_) => DataType::U16,
            DataValue::U32(_) => DataType::U32,
            DataValue::U64(_) => DataType::U64,
            DataValue::F32(_) => DataType::F32,
            DataValue::F64(_) => DataType::F64,
            DataValue::String(_) => DataType::String,
            DataValue::Bytes(_) => DataType::Bytes,
            DataValue::Array(_) => DataType::Array,
            DataValue::Map(_) => DataType::Map,
            DataValue::Bool(_) => DataType::Bool,
            DataValue::Null => DataType::Null,
        }
    }

    /// Сериализовать значение в байты
    pub fn serialize(&self) -> Vec<u8> {
        let mut data = Vec::new();
        
        // Добавляем тип
        data.push(self.data_type() as u8);
        
        match self {
            DataValue::U8(v) => data.push(*v),
            DataValue::U16(v) => data.extend_from_slice(&v.to_le_bytes()),
            DataValue::U32(v) => data.extend_from_slice(&v.to_le_bytes()),
            DataValue::U64(v) => data.extend_from_slice(&v.to_le_bytes()),
            DataValue::F32(v) => data.extend_from_slice(&v.to_le_bytes()),
            DataValue::F64(v) => data.extend_from_slice(&v.to_le_bytes()),
            DataValue::String(s) => {
                data.extend_from_slice(&(s.len() as u32).to_le_bytes());
                data.extend_from_slice(s.as_bytes());
            }
            DataValue::Bytes(b) => {
                data.extend_from_slice(&(b.len() as u32).to_le_bytes());
                data.extend_from_slice(b);
            }
            DataValue::Array(arr) => {
                data.extend_from_slice(&(arr.len() as u32).to_le_bytes());
                for item in arr {
                    data.extend_from_slice(&item.serialize());
                }
            }
            DataValue::Map(map) => {
                data.extend_from_slice(&(map.len() as u32).to_le_bytes());
                for (key, value) in map {
                    data.extend_from_slice(&(key.len() as u32).to_le_bytes());
                    data.extend_from_slice(key.as_bytes());
                    data.extend_from_slice(&value.serialize());
                }
            }
            DataValue::Bool(v) => data.push(if *v { 1 } else { 0 }),
            DataValue::Null => {}, // Ничего не добавляем
        }
        
        data
    }

    /// Десериализовать значение из байтов
    pub fn deserialize(data: &[u8]) -> Result<(Self, usize)> {
        if data.is_empty() {
            return Err(crate::error::ParserError::Parsing(
                crate::error::parser::ParsingError::InsufficientData {
                    required: 1,
                    available: 0,
                }
            ));
        }

        let data_type = DataType::from_u8(data[0])
            .ok_or_else(|| crate::error::ParserError::Validation(
                crate::error::validation::ValidationError::FormatError {
                    position: 0,
                    message: "Некорректный тип данных".to_string(),
                }
            ))?;

        let mut pos = 1;

        match data_type {
            DataType::U8 => {
                if data.len() < pos + 1 {
                    return Err(crate::error::ParserError::Parsing(
                        crate::error::parser::ParsingError::InsufficientData {
                            required: pos + 1,
                            available: data.len(),
                        }
                    ));
                }
                Ok((DataValue::U8(data[pos]), pos + 1))
            }
            DataType::U16 => {
                if data.len() < pos + 2 {
                    return Err(crate::error::ParserError::Parsing(
                        crate::error::parser::ParsingError::InsufficientData {
                            required: pos + 2,
                            available: data.len(),
                        }
                    ));
                }
                let value = u16::from_le_bytes([data[pos], data[pos + 1]]);
                Ok((DataValue::U16(value), pos + 2))
            }
            DataType::U32 => {
                if data.len() < pos + 4 {
                    return Err(crate::error::ParserError::Parsing(
                        crate::error::parser::ParsingError::InsufficientData {
                            required: pos + 4,
                            available: data.len(),
                        }
                    ));
                }
                let value = u32::from_le_bytes([data[pos], data[pos + 1], data[pos + 2], data[pos + 3]]);
                Ok((DataValue::U32(value), pos + 4))
            }
            DataType::U64 => {
                if data.len() < pos + 8 {
                    return Err(crate::error::ParserError::Parsing(
                        crate::error::parser::ParsingError::InsufficientData {
                            required: pos + 8,
                            available: data.len(),
                        }
                    ));
                }
                let value = u64::from_le_bytes([
                    data[pos], data[pos + 1], data[pos + 2], data[pos + 3],
                    data[pos + 4], data[pos + 5], data[pos + 6], data[pos + 7],
                ]);
                Ok((DataValue::U64(value), pos + 8))
            }
            DataType::F32 => {
                if data.len() < pos + 4 {
                    return Err(crate::error::ParserError::Parsing(
                        crate::error::parser::ParsingError::InsufficientData {
                            required: pos + 4,
                            available: data.len(),
                        }
                    ));
                }
                let value = f32::from_le_bytes([data[pos], data[pos + 1], data[pos + 2], data[pos + 3]]);
                Ok((DataValue::F32(value), pos + 4))
            }
            DataType::F64 => {
                if data.len() < pos + 8 {
                    return Err(crate::error::ParserError::Parsing(
                        crate::error::parser::ParsingError::InsufficientData {
                            required: pos + 8,
                            available: data.len(),
                        }
                    ));
                }
                let value = f64::from_le_bytes([
                    data[pos], data[pos + 1], data[pos + 2], data[pos + 3],
                    data[pos + 4], data[pos + 5], data[pos + 6], data[pos + 7],
                ]);
                Ok((DataValue::F64(value), pos + 8))
            }
            DataType::String => {
                if data.len() < pos + 4 {
                    return Err(crate::error::ParserError::Parsing(
                        crate::error::parser::ParsingError::InsufficientData {
                            required: pos + 4,
                            available: data.len(),
                        }
                    ));
                }
                let len = u32::from_le_bytes([data[pos], data[pos + 1], data[pos + 2], data[pos + 3]]) as usize;
                pos += 4;
                
                if data.len() < pos + len {
                    return Err(crate::error::ParserError::Parsing(
                        crate::error::parser::ParsingError::InsufficientData {
                            required: pos + len,
                            available: data.len(),
                        }
                    ));
                }
                
                let string = String::from_utf8_lossy(&data[pos..pos + len]).to_string();
                Ok((DataValue::String(string), pos + len))
            }
            DataType::Bytes => {
                if data.len() < pos + 4 {
                    return Err(crate::error::ParserError::Parsing(
                        crate::error::parser::ParsingError::InsufficientData {
                            required: pos + 4,
                            available: data.len(),
                        }
                    ));
                }
                let len = u32::from_le_bytes([data[pos], data[pos + 1], data[pos + 2], data[pos + 3]]) as usize;
                pos += 4;
                
                if data.len() < pos + len {
                    return Err(crate::error::ParserError::Parsing(
                        crate::error::parser::ParsingError::InsufficientData {
                            required: pos + len,
                            available: data.len(),
                        }
                    ));
                }
                
                let bytes = data[pos..pos + len].to_vec();
                Ok((DataValue::Bytes(bytes), pos + len))
            }
            DataType::Array => {
                if data.len() < pos + 4 {
                    return Err(crate::error::ParserError::Parsing(
                        crate::error::parser::ParsingError::InsufficientData {
                            required: pos + 4,
                            available: data.len(),
                        }
                    ));
                }
                let len = u32::from_le_bytes([data[pos], data[pos + 1], data[pos + 2], data[pos + 3]]) as usize;
                pos += 4;
                
                let mut array = Vec::with_capacity(len);
                for _ in 0..len {
                    let (value, consumed) = DataValue::deserialize(&data[pos..])?;
                    array.push(value);
                    pos += consumed;
                }
                
                Ok((DataValue::Array(array), pos))
            }
            DataType::Map => {
                if data.len() < pos + 4 {
                    return Err(crate::error::ParserError::Parsing(
                        crate::error::parser::ParsingError::InsufficientData {
                            required: pos + 4,
                            available: data.len(),
                        }
                    ));
                }
                let len = u32::from_le_bytes([data[pos], data[pos + 1], data[pos + 2], data[pos + 3]]) as usize;
                pos += 4;
                
                let mut map = std::collections::HashMap::new();
                for _ in 0..len {
                    // Читаем ключ
                    if data.len() < pos + 4 {
                        return Err(crate::error::ParserError::Parsing(
                            crate::error::parser::ParsingError::InsufficientData {
                                required: pos + 4,
                                available: data.len(),
                            }
                        ));
                    }
                    let key_len = u32::from_le_bytes([data[pos], data[pos + 1], data[pos + 2], data[pos + 3]]) as usize;
                    pos += 4;
                    
                    if data.len() < pos + key_len {
                        return Err(crate::error::ParserError::Parsing(
                            crate::error::parser::ParsingError::InsufficientData {
                                required: pos + key_len,
                                available: data.len(),
                            }
                        ));
                    }
                    
                    let key = String::from_utf8_lossy(&data[pos..pos + key_len]).to_string();
                    pos += key_len;
                    
                    // Читаем значение
                    let (value, consumed) = DataValue::deserialize(&data[pos..])?;
                    pos += consumed;
                    
                    map.insert(key, value);
                }
                
                Ok((DataValue::Map(map), pos))
            }
            DataType::Bool => {
                if data.len() < pos + 1 {
                    return Err(crate::error::ParserError::Parsing(
                        crate::error::parser::ParsingError::InsufficientData {
                            required: pos + 1,
                            available: data.len(),
                        }
                    ));
                }
                let value = data[pos] != 0;
                Ok((DataValue::Bool(value), pos + 1))
            }
            DataType::Null => {
                Ok((DataValue::Null, pos))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_data_type_properties() {
        assert_eq!(DataType::U8.size(), Some(1));
        assert_eq!(DataType::U32.size(), Some(4));
        assert_eq!(DataType::String.size(), None);
        
        assert!(DataType::U32.is_numeric());
        assert!(DataType::U32.is_integer());
        assert!(!DataType::F32.is_integer());
        assert!(DataType::F32.is_float());
    }

    #[test]
    fn test_data_value_serialization() {
        let value = DataValue::U32(12345);
        let data = value.serialize();
        let (deserialized, _) = DataValue::deserialize(&data).unwrap();
        assert_eq!(value, deserialized);
    }

    #[test]
    fn test_data_value_string() {
        let value = DataValue::String("Hello, World!".to_string());
        let data = value.serialize();
        let (deserialized, _) = DataValue::deserialize(&data).unwrap();
        assert_eq!(value, deserialized);
    }

    #[test]
    fn test_data_value_array() {
        let value = DataValue::Array(vec![
            DataValue::U32(1),
            DataValue::String("test".to_string()),
        ]);
        let data = value.serialize();
        let (deserialized, _) = DataValue::deserialize(&data).unwrap();
        assert_eq!(value, deserialized);
    }

    #[test]
    fn test_data_value_map() {
        let mut map = std::collections::HashMap::new();
        map.insert("key1".to_string(), DataValue::U32(42));
        map.insert("key2".to_string(), DataValue::String("value".to_string()));
        
        let value = DataValue::Map(map);
        let data = value.serialize();
        let (deserialized, _) = DataValue::deserialize(&data).unwrap();
        assert_eq!(value, deserialized);
    }
}
