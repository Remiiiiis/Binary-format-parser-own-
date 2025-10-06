//! Парсинг данных

use crate::error::{parser::ParsingError, Result};
use crate::format::{DataBlock, BlockType, DataValue};
use nom::{
    bytes::complete::{tag, take},
    number::complete::{le_u32, le_u8},
    sequence::tuple,
    multi::count,
    IResult,
};

/// Парсинг блоков данных
pub fn parse_data_blocks(input: &[u8]) -> Result<(&[u8], Vec<DataBlock>), ParsingError> {
    let mut remaining = input;
    let mut blocks = Vec::new();
    
    while !remaining.is_empty() {
        match parse_data_block(remaining) {
            Ok((new_remaining, block)) => {
                blocks.push(block);
                remaining = new_remaining;
            }
            Err(e) => {
                return Err(ParsingError::InvalidData {
                    position: input.len() - remaining.len(),
                    message: format!("Ошибка парсинга блока данных: {:?}", e),
                });
            }
        }
    }
    
    Ok((remaining, blocks))
}

/// Парсинг одного блока данных
pub fn parse_data_block(input: &[u8]) -> Result<(&[u8], DataBlock), ParsingError> {
    let result = data_block_parser(input);
    
    match result {
        Ok((remaining, (id, block_type, flags, data))) => {
            let block = DataBlock {
                id,
                block_type: BlockType::from_u8(block_type),
                data: data.to_vec(),
                flags,
            };
            Ok((remaining, block))
        }
        Err(nom::Err::Incomplete(_)) => {
            Err(ParsingError::InsufficientData {
                required: 13, // Минимальный размер блока
                available: input.len(),
            })
        }
        Err(nom::Err::Error(e)) | Err(nom::Err::Failure(e)) => {
            Err(ParsingError::InvalidData {
                position: e.input.len(),
                message: format!("Ошибка парсинга блока: {:?}", e.code),
            })
        }
    }
}

/// Парсер блока данных с использованием nom
fn data_block_parser(input: &[u8]) -> IResult<&[u8], (u32, u8, u32, &[u8])> {
    let (input, id) = le_u32(input)?;
    let (input, block_type) = le_u8(input)?;
    let (input, flags) = le_u32(input)?;
    let (input, data_size) = le_u32(input)?;
    let (input, data) = take(data_size)(input)?;
    
    Ok((input, (id, block_type, flags, data)))
}

/// Парсинг значений данных
pub fn parse_data_values(input: &[u8]) -> Result<(&[u8], Vec<DataValue>), ParsingError> {
    let result = data_values_parser(input);
    
    match result {
        Ok((remaining, values)) => Ok((remaining, values)),
        Err(nom::Err::Incomplete(_)) => {
            Err(ParsingError::InsufficientData {
                required: 1,
                available: input.len(),
            })
        }
        Err(nom::Err::Error(e)) | Err(nom::Err::Failure(e)) => {
            Err(ParsingError::InvalidData {
                position: e.input.len(),
                message: format!("Ошибка парсинга значений: {:?}", e.code),
            })
        }
    }
}

/// Парсер значений данных
fn data_values_parser(input: &[u8]) -> IResult<&[u8], Vec<DataValue>> {
    let mut remaining = input;
    let mut values = Vec::new();
    
    while !remaining.is_empty() {
        match DataValue::deserialize(remaining) {
            Ok((value, consumed)) => {
                values.push(value);
                remaining = &remaining[consumed..];
            }
            Err(_) => break,
        }
    }
    
    Ok((remaining, values))
}

/// Парсинг массива значений
pub fn parse_value_array(input: &[u8]) -> Result<(&[u8], Vec<DataValue>), ParsingError> {
    let result = value_array_parser(input);
    
    match result {
        Ok((remaining, values)) => Ok((remaining, values)),
        Err(nom::Err::Incomplete(_)) => {
            Err(ParsingError::InsufficientData {
                required: 4,
                available: input.len(),
            })
        }
        Err(nom::Err::Error(e)) | Err(nom::Err::Failure(e)) => {
            Err(ParsingError::InvalidData {
                position: e.input.len(),
                message: format!("Ошибка парсинга массива: {:?}", e.code),
            })
        }
    }
}

/// Парсер массива значений
fn value_array_parser(input: &[u8]) -> IResult<&[u8], Vec<DataValue>> {
    let (input, count) = le_u32(input)?;
    let (input, values) = count(parse_single_value, count as usize)(input)?;
    
    Ok((input, values))
}

/// Парсинг одного значения
fn parse_single_value(input: &[u8]) -> IResult<&[u8], DataValue> {
    match DataValue::deserialize(input) {
        Ok((value, consumed)) => Ok((&input[consumed..], value)),
        Err(_) => Err(nom::Err::Error(nom::error::Error::new(input, nom::error::ErrorKind::Tag))),
    }
}

/// Парсинг битовых данных с использованием bitvec
pub fn parse_bit_data(input: &[u8]) -> Result<(&[u8], bitvec::vec::BitVec<u8, bitvec::order::Lsb0>), ParsingError> {
    let result = bit_data_parser(input);
    
    match result {
        Ok((remaining, data)) => Ok((remaining, data)),
        Err(nom::Err::Incomplete(_)) => {
            Err(ParsingError::InsufficientData {
                required: 4,
                available: input.len(),
            })
        }
        Err(nom::Err::Error(e)) | Err(nom::Err::Failure(e)) => {
            Err(ParsingError::InvalidData {
                position: e.input.len(),
                message: format!("Ошибка парсинга битовых данных: {:?}", e.code),
            })
        }
    }
}

/// Парсер битовых данных
fn bit_data_parser(input: &[u8]) -> IResult<&[u8], bitvec::vec::BitVec<u8, bitvec::order::Lsb0>> {
    let (input, bit_count) = le_u32(input)?;
    let byte_count = (bit_count + 7) / 8; // Округляем вверх до байта
    let (input, data) = take(byte_count)(input)?;
    
    let mut bitvec = bitvec::vec::BitVec::<u8, bitvec::order::Lsb0>::from_slice(data);
    bitvec.truncate(bit_count as usize); // Обрезаем до нужного количества битов
    
    Ok((input, bitvec))
}

/// Парсинг структурированных данных
pub fn parse_structured_data(input: &[u8]) -> Result<(&[u8], std::collections::HashMap<String, DataValue>), ParsingError> {
    let result = structured_data_parser(input);
    
    match result {
        Ok((remaining, data)) => Ok((remaining, data)),
        Err(nom::Err::Incomplete(_)) => {
            Err(ParsingError::InsufficientData {
                required: 4,
                available: input.len(),
            })
        }
        Err(nom::Err::Error(e)) | Err(nom::Err::Failure(e)) => {
            Err(ParsingError::InvalidData {
                position: e.input.len(),
                message: format!("Ошибка парсинга структурированных данных: {:?}", e.code),
            })
        }
    }
}

/// Парсер структурированных данных
fn structured_data_parser(input: &[u8]) -> IResult<&[u8], std::collections::HashMap<String, DataValue>> {
    let (input, count) = le_u32(input)?;
    let mut map = std::collections::HashMap::new();
    
    for _ in 0..count {
        let (input, key_len) = le_u32(input)?;
        let (input, key_bytes) = take(key_len)(input)?;
        let key = String::from_utf8_lossy(key_bytes).to_string();
        
        let (input, value) = parse_single_value(input)?;
        map.insert(key, value);
    }
    
    Ok((input, map))
}

impl BlockType {
    /// Преобразовать из u8
    pub fn from_u8(value: u8) -> Self {
        match value {
            0 => BlockType::Main,
            1 => BlockType::Metadata,
            2 => BlockType::Index,
            3 => BlockType::Backup,
            n => BlockType::Custom(n as u32),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_data_block() {
        let mut data = Vec::new();
        data.extend_from_slice(&1u32.to_le_bytes()); // id
        data.push(0); // block_type (Main)
        data.extend_from_slice(&0u32.to_le_bytes()); // flags
        data.extend_from_slice(&4u32.to_le_bytes()); // data_size
        data.extend_from_slice(b"test"); // data
        
        let (remaining, block) = parse_data_block(&data).unwrap();
        assert_eq!(remaining.len(), 0);
        assert_eq!(block.id, 1);
        assert_eq!(block.block_type, BlockType::Main);
        assert_eq!(block.data, b"test");
    }

    #[test]
    fn test_parse_data_blocks() {
        let mut data = Vec::new();
        
        // Первый блок
        data.extend_from_slice(&1u32.to_le_bytes());
        data.push(0);
        data.extend_from_slice(&0u32.to_le_bytes());
        data.extend_from_slice(&4u32.to_le_bytes());
        data.extend_from_slice(b"test");
        
        // Второй блок
        data.extend_from_slice(&2u32.to_le_bytes());
        data.push(1);
        data.extend_from_slice(&0u32.to_le_bytes());
        data.extend_from_slice(&5u32.to_le_bytes());
        data.extend_from_slice(b"hello");
        
        let (remaining, blocks) = parse_data_blocks(&data).unwrap();
        assert_eq!(remaining.len(), 0);
        assert_eq!(blocks.len(), 2);
        assert_eq!(blocks[0].id, 1);
        assert_eq!(blocks[1].id, 2);
    }

    #[test]
    fn test_parse_value_array() {
        let value1 = DataValue::U32(42);
        let value2 = DataValue::String("test".to_string());
        
        let mut data = Vec::new();
        data.extend_from_slice(&2u32.to_le_bytes()); // count
        data.extend_from_slice(&value1.serialize());
        data.extend_from_slice(&value2.serialize());
        
        let (remaining, values) = parse_value_array(&data).unwrap();
        assert_eq!(remaining.len(), 0);
        assert_eq!(values.len(), 2);
        assert_eq!(values[0], value1);
        assert_eq!(values[1], value2);
    }

    #[test]
    fn test_parse_bit_data() {
        let mut data = Vec::new();
        data.extend_from_slice(&10u32.to_le_bytes()); // 10 битов
        data.push(0b10101010); // 8 битов
        data.push(0b11000000); // 2 бита
        
        let (remaining, bitvec) = parse_bit_data(&data).unwrap();
        assert_eq!(remaining.len(), 0);
        assert_eq!(bitvec.len(), 10);
        assert_eq!(bitvec[0], false);
        assert_eq!(bitvec[1], true);
        assert_eq!(bitvec[2], false);
        assert_eq!(bitvec[3], true);
    }

    #[test]
    fn test_parse_structured_data() {
        let mut data = Vec::new();
        data.extend_from_slice(&1u32.to_le_bytes()); // count
        
        // Ключ
        data.extend_from_slice(&4u32.to_le_bytes()); // key_len
        data.extend_from_slice(b"test"); // key
        
        // Значение
        data.extend_from_slice(&DataValue::U32(42).serialize());
        
        let (remaining, map) = parse_structured_data(&data).unwrap();
        assert_eq!(remaining.len(), 0);
        assert_eq!(map.len(), 1);
        assert_eq!(map.get("test"), Some(&DataValue::U32(42)));
    }
}
