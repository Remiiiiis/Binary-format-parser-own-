# Парсер бинарного формата (own)

Высокопроизводительный парсер собственного бинарного формата, написанный на Rust с использованием nom и bitvec для эффективного парсинга битовых потоков.

## Особенности

- 🔍 **Эффективный парсинг** - Использует nom для комбинаторного парсинга
- 🔢 **Работа с битами** - bitvec для точной работы с битовыми данными
- ✅ **Проверка целостности** - CRC проверка для валидации данных
- 🚨 **Надежная обработка ошибок** - Собственные типы ошибок с подробной информацией
- 📊 **Бенчмарки** - Встроенные тесты производительности
- 🧪 **Тестирование** - Полное покрытие тестами включая property-based тесты

## Структура проекта

```
src/
├── lib.rs                 # Основная библиотека
├── main.rs               # Пример использования
├── error/                # Типы ошибок
│   ├── mod.rs
│   ├── parser.rs         # Ошибки парсинга
│   ├── validation.rs     # Ошибки валидации
│   └── crc.rs           # Ошибки CRC
├── parser/               # Парсеры
│   ├── mod.rs
│   ├── header.rs         # Парсинг заголовков
│   ├── data.rs          # Парсинг данных
│   ├── metadata.rs      # Парсинг метаданных
│   └── utils.rs         # Утилиты парсинга
├── validation/           # Валидация
│   ├── mod.rs
│   ├── crc.rs           # CRC проверки
│   ├── format.rs        # Валидация формата
│   └── integrity.rs     # Проверка целостности
├── format/              # Форматы данных
│   ├── mod.rs
│   ├── header.rs        # Структуры заголовков
│   ├── metadata.rs      # Метаданные
│   └── types.rs         # Типы данных
├── utils/               # Утилиты
│   ├── mod.rs
│   ├── bitops.rs        # Битовые операции
│   ├── endian.rs        # Работа с порядком байтов
│   └── helpers.rs       # Вспомогательные функции
├── tests/               # Интеграционные тесты
└── examples/            # Примеры использования
    ├── basic.rs
    ├── advanced.rs
    └── custom_format.rs
```

## Быстрый старт

### Установка зависимостей

```bash
cargo build
```

### Базовое использование

```rust
use binary_format_parser::{Parser, ParserConfig};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let data = std::fs::read("example.bin")?;
    let parser = Parser::new(ParserConfig::default());
    
    match parser.parse(&data) {
        Ok(result) => {
            println!("Парсинг успешен!");
            println!("Заголовок: {:?}", result.header);
            println!("Метаданные: {:?}", result.metadata);
            println!("Данные: {} байт", result.data.len());
        }
        Err(e) => {
            eprintln!("Ошибка парсинга: {}", e);
        }
    }
    
    Ok(())
}
```

### Продвинутое использование

```rust
use binary_format_parser::{
    Parser, ParserConfig, ValidationLevel, 
    error::ParserError
};

fn advanced_parsing() -> Result<(), ParserError> {
    let config = ParserConfig::builder()
        .validation_level(ValidationLevel::Strict)
        .crc_validation(true)
        .allow_partial_parsing(false)
        .build();
    
    let parser = Parser::new(config);
    let data = std::fs::read("complex.bin")?;
    
    let result = parser.parse(&data)?;
    
    // Работа с результатами
    if result.has_metadata() {
        println!("Версия формата: {}", result.metadata.version);
        println!("Время создания: {}", result.metadata.timestamp);
    }
    
    Ok(())
}
```

## API Документация

### Основные типы

- `Parser` - Основной парсер
- `ParserConfig` - Конфигурация парсера
- `ParseResult` - Результат парсинга
- `Header` - Заголовок файла
- `Metadata` - Метаданные

### Обработка ошибок

Проект использует собственную иерархию ошибок:

```rust
use binary_format_parser::error::{ParserError, ValidationError, CrcError};

match parser.parse(data) {
    Err(ParserError::Validation(ValidationError::CrcMismatch { expected, actual })) => {
        eprintln!("CRC не совпадает: ожидался {}, получен {}", expected, actual);
    }
    Err(ParserError::Parsing(e)) => {
        eprintln!("Ошибка парсинга: {}", e);
    }
    Err(e) => {
        eprintln!("Другая ошибка: {}", e);
    }
    Ok(result) => {
        // Успешный парсинг
    }
}
```

## Тестирование

### Запуск тестов

```bash
# Все тесты
cargo test

# Только unit тесты
cargo test --lib

# Только интеграционные тесты
cargo test --test '*'

# Property-based тесты
cargo test --features proptest
```

### Бенчмарки

```bash
cargo bench
```

## Примеры

Смотрите папку `examples/` для подробных примеров использования:

- `basic.rs` - Базовое использование
- `advanced.rs` - Продвинутые возможности
- `custom_format.rs` - Создание собственного формата

## Производительность

Парсер оптимизирован для высокой производительности:

- Нулевые аллокации в hot path
- Эффективное использование nom комбинаторов
- Быстрые CRC вычисления
- Оптимизированная работа с битами

## Лицензия

MIT License - см. файл [LICENSE](LICENSE) для деталей.

## Вклад в проект

1. Форкните репозиторий
2. Создайте ветку для вашей функции (`git checkout -b feature/amazing-feature`)
3. Зафиксируйте изменения (`git commit -m 'Add some amazing feature'`)
4. Отправьте в ветку (`git push origin feature/amazing-feature`)
5. Откройте Pull Request

## Поддержка

Если у вас есть вопросы или проблемы, пожалуйста:

1. Проверьте [Issues](https://github.com/yourusername/binary-format-parser/issues)
2. Создайте новое issue с подробным описанием
3. Приложите минимальный воспроизводимый пример
