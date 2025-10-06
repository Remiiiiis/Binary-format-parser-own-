//! Работа с порядком байтов (endianness)

use byteorder::{ByteOrder, LittleEndian, BigEndian, NativeEndian};

/// Типы порядка байтов
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Endianness {
    /// Младший байт сначала (Little Endian)
    Little,
    /// Старший байт сначала (Big Endian)
    Big,
    /// Порядок байтов текущей системы
    Native,
}

impl Default for Endianness {
    fn default() -> Self {
        Self::Little
    }
}

impl Endianness {
    /// Определить порядок байтов системы
    pub fn detect_system_endianness() -> Self {
        let test_value = 0x12345678u32;
        let bytes = test_value.to_ne_bytes();
        
        if bytes[0] == 0x12 {
            Self::Big
        } else {
            Self::Little
        }
    }

    /// Проверить, является ли система little-endian
    pub fn is_little_endian() -> bool {
        Self::detect_system_endianness() == Self::Little
    }

    /// Проверить, является ли система big-endian
    pub fn is_big_endian() -> bool {
        Self::detect_system_endianness() == Self::Big
    }
}

/// Утилиты для работы с порядком байтов
pub struct EndianUtils;

impl EndianUtils {
    /// Чтение u16 с указанным порядком байтов
    pub fn read_u16(data: &[u8], endianness: Endianness) -> Result<u16, String> {
        if data.len() < 2 {
            return Err("Недостаточно данных для чтения u16".to_string());
        }

        let value = match endianness {
            Endianness::Little => LittleEndian::read_u16(data),
            Endianness::Big => BigEndian::read_u16(data),
            Endianness::Native => NativeEndian::read_u16(data),
        };

        Ok(value)
    }

    /// Чтение u32 с указанным порядком байтов
    pub fn read_u32(data: &[u8], endianness: Endianness) -> Result<u32, String> {
        if data.len() < 4 {
            return Err("Недостаточно данных для чтения u32".to_string());
        }

        let value = match endianness {
            Endianness::Little => LittleEndian::read_u32(data),
            Endianness::Big => BigEndian::read_u32(data),
            Endianness::Native => NativeEndian::read_u32(data),
        };

        Ok(value)
    }

    /// Чтение u64 с указанным порядком байтов
    pub fn read_u64(data: &[u8], endianness: Endianness) -> Result<u64, String> {
        if data.len() < 8 {
            return Err("Недостаточно данных для чтения u64".to_string());
        }

        let value = match endianness {
            Endianness::Little => LittleEndian::read_u64(data),
            Endianness::Big => BigEndian::read_u64(data),
            Endianness::Native => NativeEndian::read_u64(data),
        };

        Ok(value)
    }

    /// Чтение i16 с указанным порядком байтов
    pub fn read_i16(data: &[u8], endianness: Endianness) -> Result<i16, String> {
        if data.len() < 2 {
            return Err("Недостаточно данных для чтения i16".to_string());
        }

        let value = match endianness {
            Endianness::Little => LittleEndian::read_i16(data),
            Endianness::Big => BigEndian::read_i16(data),
            Endianness::Native => NativeEndian::read_i16(data),
        };

        Ok(value)
    }

    /// Чтение i32 с указанным порядком байтов
    pub fn read_i32(data: &[u8], endianness: Endianness) -> Result<i32, String> {
        if data.len() < 4 {
            return Err("Недостаточно данных для чтения i32".to_string());
        }

        let value = match endianness {
            Endianness::Little => LittleEndian::read_i32(data),
            Endianness::Big => BigEndian::read_i32(data),
            Endianness::Native => NativeEndian::read_i32(data),
        };

        Ok(value)
    }

    /// Чтение i64 с указанным порядком байтов
    pub fn read_i64(data: &[u8], endianness: Endianness) -> Result<i64, String> {
        if data.len() < 8 {
            return Err("Недостаточно данных для чтения i64".to_string());
        }

        let value = match endianness {
            Endianness::Little => LittleEndian::read_i64(data),
            Endianness::Big => BigEndian::read_i64(data),
            Endianness::Native => NativeEndian::read_i64(data),
        };

        Ok(value)
    }

    /// Чтение f32 с указанным порядком байтов
    pub fn read_f32(data: &[u8], endianness: Endianness) -> Result<f32, String> {
        if data.len() < 4 {
            return Err("Недостаточно данных для чтения f32".to_string());
        }

        let value = match endianness {
            Endianness::Little => LittleEndian::read_f32(data),
            Endianness::Big => BigEndian::read_f32(data),
            Endianness::Native => NativeEndian::read_f32(data),
        };

        Ok(value)
    }

    /// Чтение f64 с указанным порядком байтов
    pub fn read_f64(data: &[u8], endianness: Endianness) -> Result<f64, String> {
        if data.len() < 8 {
            return Err("Недостаточно данных для чтения f64".to_string());
        }

        let value = match endianness {
            Endianness::Little => LittleEndian::read_f64(data),
            Endianness::Big => BigEndian::read_f64(data),
            Endianness::Native => NativeEndian::read_f64(data),
        };

        Ok(value)
    }

    /// Запись u16 с указанным порядком байтов
    pub fn write_u16(data: &mut [u8], value: u16, endianness: Endianness) -> Result<(), String> {
        if data.len() < 2 {
            return Err("Недостаточно места для записи u16".to_string());
        }

        match endianness {
            Endianness::Little => LittleEndian::write_u16(data, value),
            Endianness::Big => BigEndian::write_u16(data, value),
            Endianness::Native => NativeEndian::write_u16(data, value),
        }

        Ok(())
    }

    /// Запись u32 с указанным порядком байтов
    pub fn write_u32(data: &mut [u8], value: u32, endianness: Endianness) -> Result<(), String> {
        if data.len() < 4 {
            return Err("Недостаточно места для записи u32".to_string());
        }

        match endianness {
            Endianness::Little => LittleEndian::write_u32(data, value),
            Endianness::Big => BigEndian::write_u32(data, value),
            Endianness::Native => NativeEndian::write_u32(data, value),
        }

        Ok(())
    }

    /// Запись u64 с указанным порядком байтов
    pub fn write_u64(data: &mut [u8], value: u64, endianness: Endianness) -> Result<(), String> {
        if data.len() < 8 {
            return Err("Недостаточно места для записи u64".to_string());
        }

        match endianness {
            Endianness::Little => LittleEndian::write_u64(data, value),
            Endianness::Big => BigEndian::write_u64(data, value),
            Endianness::Native => NativeEndian::write_u64(data, value),
        }

        Ok(())
    }

    /// Запись i16 с указанным порядком байтов
    pub fn write_i16(data: &mut [u8], value: i16, endianness: Endianness) -> Result<(), String> {
        if data.len() < 2 {
            return Err("Недостаточно места для записи i16".to_string());
        }

        match endianness {
            Endianness::Little => LittleEndian::write_i16(data, value),
            Endianness::Big => BigEndian::write_i16(data, value),
            Endianness::Native => NativeEndian::write_i16(data, value),
        }

        Ok(())
    }

    /// Запись i32 с указанным порядком байтов
    pub fn write_i32(data: &mut [u8], value: i32, endianness: Endianness) -> Result<(), String> {
        if data.len() < 4 {
            return Err("Недостаточно места для записи i32".to_string());
        }

        match endianness {
            Endianness::Little => LittleEndian::write_i32(data, value),
            Endianness::Big => BigEndian::write_i32(data, value),
            Endianness::Native => NativeEndian::write_i32(data, value),
        }

        Ok(())
    }

    /// Запись i64 с указанным порядком байтов
    pub fn write_i64(data: &mut [u8], value: i64, endianness: Endianness) -> Result<(), String> {
        if data.len() < 8 {
            return Err("Недостаточно места для записи i64".to_string());
        }

        match endianness {
            Endianness::Little => LittleEndian::write_i64(data, value),
            Endianness::Big => BigEndian::write_i64(data, value),
            Endianness::Native => NativeEndian::write_i64(data, value),
        }

        Ok(())
    }

    /// Запись f32 с указанным порядком байтов
    pub fn write_f32(data: &mut [u8], value: f32, endianness: Endianness) -> Result<(), String> {
        if data.len() < 4 {
            return Err("Недостаточно места для записи f32".to_string());
        }

        match endianness {
            Endianness::Little => LittleEndian::write_f32(data, value),
            Endianness::Big => BigEndian::write_f32(data, value),
            Endianness::Native => NativeEndian::write_f32(data, value),
        }

        Ok(())
    }

    /// Запись f64 с указанным порядком байтов
    pub fn write_f64(data: &mut [u8], value: f64, endianness: Endianness) -> Result<(), String> {
        if data.len() < 8 {
            return Err("Недостаточно места для записи f64".to_string());
        }

        match endianness {
            Endianness::Little => LittleEndian::write_f64(data, value),
            Endianness::Big => BigEndian::write_f64(data, value),
            Endianness::Native => NativeEndian::write_f64(data, value),
        }

        Ok(())
    }

    /// Преобразование между порядками байтов
    pub fn convert_endianness(data: &mut [u8], from: Endianness, to: Endianness) {
        if from == to {
            return;
        }

        match (from, to) {
            (Endianness::Little, Endianness::Big) | (Endianness::Big, Endianness::Little) => {
                data.reverse();
            }
            _ => {
                // Для Native endianness используем системный порядок байтов
                if (from == Endianness::Native && !Endianness::is_little_endian()) ||
                   (to == Endianness::Native && Endianness::is_little_endian()) {
                    data.reverse();
                }
            }
        }
    }

    /// Проверка BOM (Byte Order Mark) для UTF-16
    pub fn detect_utf16_bom(data: &[u8]) -> Option<Endianness> {
        if data.len() < 2 {
            return None;
        }

        match &data[0..2] {
            [0xFF, 0xFE] => Some(Endianness::Little),
            [0xFE, 0xFF] => Some(Endianness::Big),
            _ => None,
        }
    }

    /// Проверка BOM для UTF-32
    pub fn detect_utf32_bom(data: &[u8]) -> Option<Endianness> {
        if data.len() < 4 {
            return None;
        }

        match &data[0..4] {
            [0xFF, 0xFE, 0x00, 0x00] => Some(Endianness::Little),
            [0x00, 0x00, 0xFE, 0xFF] => Some(Endianness::Big),
            _ => None,
        }
    }

    /// Автоматическое определение порядка байтов по BOM
    pub fn detect_bom(data: &[u8]) -> Option<Endianness> {
        Self::detect_utf16_bom(data).or_else(|| Self::detect_utf32_bom(data))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_endianness_detection() {
        let endianness = Endianness::detect_system_endianness();
        assert!(matches!(endianness, Endianness::Little | Endianness::Big));
    }

    #[test]
    fn test_read_u16() {
        let data = [0x34, 0x12]; // Little endian representation of 0x1234
        let value = EndianUtils::read_u16(&data, Endianness::Little).unwrap();
        assert_eq!(value, 0x1234);

        let value = EndianUtils::read_u16(&data, Endianness::Big).unwrap();
        assert_eq!(value, 0x3412);
    }

    #[test]
    fn test_read_u32() {
        let data = [0x78, 0x56, 0x34, 0x12]; // Little endian representation of 0x12345678
        let value = EndianUtils::read_u32(&data, Endianness::Little).unwrap();
        assert_eq!(value, 0x12345678);

        let value = EndianUtils::read_u32(&data, Endianness::Big).unwrap();
        assert_eq!(value, 0x78563412);
    }

    #[test]
    fn test_write_u32() {
        let mut data = [0u8; 4];
        EndianUtils::write_u32(&mut data, 0x12345678, Endianness::Little).unwrap();
        assert_eq!(data, [0x78, 0x56, 0x34, 0x12]);

        let mut data = [0u8; 4];
        EndianUtils::write_u32(&mut data, 0x12345678, Endianness::Big).unwrap();
        assert_eq!(data, [0x12, 0x34, 0x56, 0x78]);
    }

    #[test]
    fn test_convert_endianness() {
        let mut data = [0x78, 0x56, 0x34, 0x12]; // Little endian
        EndianUtils::convert_endianness(&mut data, Endianness::Little, Endianness::Big);
        assert_eq!(data, [0x12, 0x34, 0x56, 0x78]); // Big endian

        EndianUtils::convert_endianness(&mut data, Endianness::Big, Endianness::Little);
        assert_eq!(data, [0x78, 0x56, 0x34, 0x12]); // Little endian
    }

    #[test]
    fn test_detect_utf16_bom() {
        let little_bom = [0xFF, 0xFE];
        let big_bom = [0xFE, 0xFF];
        let no_bom = [0x00, 0x00];

        assert_eq!(EndianUtils::detect_utf16_bom(&little_bom), Some(Endianness::Little));
        assert_eq!(EndianUtils::detect_utf16_bom(&big_bom), Some(Endianness::Big));
        assert_eq!(EndianUtils::detect_utf16_bom(&no_bom), None);
    }

    #[test]
    fn test_detect_utf32_bom() {
        let little_bom = [0xFF, 0xFE, 0x00, 0x00];
        let big_bom = [0x00, 0x00, 0xFE, 0xFF];
        let no_bom = [0x00, 0x00, 0x00, 0x00];

        assert_eq!(EndianUtils::detect_utf32_bom(&little_bom), Some(Endianness::Little));
        assert_eq!(EndianUtils::detect_utf32_bom(&big_bom), Some(Endianness::Big));
        assert_eq!(EndianUtils::detect_utf32_bom(&no_bom), None);
    }

    #[test]
    fn test_insufficient_data() {
        let data = [0x12];
        assert!(EndianUtils::read_u16(&data, Endianness::Little).is_err());
        assert!(EndianUtils::read_u32(&data, Endianness::Little).is_err());
    }

    #[test]
    fn test_insufficient_space() {
        let mut data = [0u8; 2];
        assert!(EndianUtils::write_u32(&mut data, 0x12345678, Endianness::Little).is_err());
    }
}
