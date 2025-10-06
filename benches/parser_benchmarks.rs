//! Бенчмарки парсера

use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId};
use binary_format_parser::{
    Parser, ParserConfig, ValidationLevel,
    format::{Header, Metadata, ContentType, Encoding, Compression},
    format::header::HeaderFlag,
};
use std::collections::HashMap;

fn create_test_data(size: usize) -> Vec<u8> {
    let mut header = Header::new(1, size as u32);
    header.set_flag(HeaderFlag::HasMetadata, true);
    
    let mut metadata = Metadata::new(ContentType::Binary);
    metadata.encoding = Encoding::Utf8;
    metadata.compression = Compression::None;
    
    // Добавляем свойства для увеличения размера
    for i in 0..10 {
        metadata.set_property(
            format!("key_{}", i),
            format!("value_{}", i.repeat(10))
        );
    }
    
    header.metadata_size = metadata.size() as u32;
    header.data_size = size as u32;
    
    let data = vec![0u8; size];
    
    let mut result = Vec::new();
    result.extend_from_slice(&header.serialize());
    result.extend_from_slice(&metadata.serialize());
    result.extend_from_slice(&data);
    
    result
}

fn benchmark_parsing(c: &mut Criterion) {
    let config = ParserConfig::builder()
        .validation_level(ValidationLevel::Standard)
        .crc_validation(true)
        .build();
    
    let parser = Parser::new(config);
    
    let mut group = c.benchmark_group("parsing");
    
    for size in [1024, 10240, 102400, 1024000].iter() {
        let test_data = create_test_data(*size);
        
        group.bench_with_input(
            BenchmarkId::new("parse", size),
            &test_data,
            |b, data| {
                b.iter(|| {
                    let result = parser.parse(black_box(data));
                    criterion::black_box(result)
                })
            },
        );
    }
    
    group.finish();
}

fn benchmark_validation_levels(c: &mut Criterion) {
    let mut group = c.benchmark_group("validation_levels");
    
    let test_data = create_test_data(10240);
    
    for level in [
        ValidationLevel::Minimal,
        ValidationLevel::Standard,
        ValidationLevel::Strict,
        ValidationLevel::Maximum,
    ].iter() {
        let config = ParserConfig::builder()
            .validation_level(*level)
            .crc_validation(true)
            .build();
        
        let parser = Parser::new(config);
        
        group.bench_with_input(
            BenchmarkId::new("validation", format!("{:?}", level)),
            &test_data,
            |b, data| {
                b.iter(|| {
                    let result = parser.parse(black_box(data));
                    criterion::black_box(result)
                })
            },
        );
    }
    
    group.finish();
}

fn benchmark_crc_validation(c: &mut Criterion) {
    let mut group = c.benchmark_group("crc_validation");
    
    let test_data = create_test_data(10240);
    
    let config_with_crc = ParserConfig::builder()
        .validation_level(ValidationLevel::Standard)
        .crc_validation(true)
        .build();
    
    let config_without_crc = ParserConfig::builder()
        .validation_level(ValidationLevel::Standard)
        .crc_validation(false)
        .build();
    
    let parser_with_crc = Parser::new(config_with_crc);
    let parser_without_crc = Parser::new(config_without_crc);
    
    group.bench_function("with_crc", |b| {
        b.iter(|| {
            let result = parser_with_crc.parse(black_box(&test_data));
            criterion::black_box(result)
        })
    });
    
    group.bench_function("without_crc", |b| {
        b.iter(|| {
            let result = parser_without_crc.parse(black_box(&test_data));
            criterion::black_box(result)
        })
    });
    
    group.finish();
}

fn benchmark_header_parsing(c: &mut Criterion) {
    let mut group = c.benchmark_group("header_parsing");
    
    let header = Header::new(1, 1024);
    let header_data = header.serialize();
    
    group.bench_function("header_serialize", |b| {
        b.iter(|| {
            let header = Header::new(black_box(1), black_box(1024));
            criterion::black_box(header.serialize())
        })
    });
    
    group.bench_function("header_deserialize", |b| {
        b.iter(|| {
            let result = Header::deserialize(black_box(&header_data));
            criterion::black_box(result)
        })
    });
    
    group.finish();
}

fn benchmark_metadata_parsing(c: &mut Criterion) {
    let mut group = c.benchmark_group("metadata_parsing");
    
    let mut metadata = Metadata::new(ContentType::Json);
    metadata.encoding = Encoding::Utf8;
    metadata.compression = Compression::Gzip;
    
    // Добавляем много свойств
    for i in 0..100 {
        metadata.set_property(
            format!("property_{}", i),
            format!("value_{}", i)
        );
    }
    
    let metadata_data = metadata.serialize();
    
    group.bench_function("metadata_serialize", |b| {
        b.iter(|| {
            let mut metadata = Metadata::new(black_box(ContentType::Json));
            for i in 0..100 {
                metadata.set_property(
                    format!("property_{}", i),
                    format!("value_{}", i)
                );
            }
            criterion::black_box(metadata.serialize())
        })
    });
    
    group.bench_function("metadata_deserialize", |b| {
        b.iter(|| {
            let result = Metadata::deserialize(black_box(&metadata_data));
            criterion::black_box(result)
        })
    });
    
    group.finish();
}

fn benchmark_crc_calculation(c: &mut Criterion) {
    use binary_format_parser::validation::crc::CrcValidator;
    
    let mut group = c.benchmark_group("crc_calculation");
    
    let validator = CrcValidator::new();
    let test_data = vec![0u8; 10240];
    
    group.bench_function("crc32", |b| {
        b.iter(|| {
            let result = validator.calculate_crc32(black_box(&test_data));
            criterion::black_box(result)
        })
    });
    
    group.bench_function("crc32c", |b| {
        b.iter(|| {
            let result = validator.calculate_crc32c(black_box(&test_data));
            criterion::black_box(result)
        })
    });
    
    group.bench_function("crc16", |b| {
        b.iter(|| {
            let result = validator.calculate_crc16(black_box(&test_data));
            criterion::black_box(result)
        })
    });
    
    group.finish();
}

fn benchmark_bit_operations(c: &mut Criterion) {
    use binary_format_parser::utils::bitops::BitOps;
    
    let mut group = c.benchmark_group("bit_operations");
    
    let test_data = vec![0xAAu8; 1024]; // 10101010...
    
    group.bench_function("count_bits", |b| {
        b.iter(|| {
            let result = BitOps::count_bits(black_box(&test_data));
            criterion::black_box(result)
        })
    });
    
    group.bench_function("find_first_set_bit", |b| {
        b.iter(|| {
            let result = BitOps::find_first_set_bit(black_box(&test_data));
            criterion::black_box(result)
        })
    });
    
    let mut mutable_data = test_data.clone();
    group.bench_function("rotate_left", |b| {
        b.iter(|| {
            BitOps::rotate_left(black_box(&mut mutable_data), 1);
            criterion::black_box(&mutable_data)
        })
    });
    
    group.finish();
}

fn benchmark_string_operations(c: &mut Criterion) {
    use binary_format_parser::utils::helpers::Helpers;
    
    let mut group = c.benchmark_group("string_operations");
    
    let test_string = "Hello, World! This is a test string with special characters: \n\r\t\"\\";
    
    group.bench_function("escape_string", |b| {
        b.iter(|| {
            let result = Helpers::escape_string(black_box(test_string));
            criterion::black_box(result)
        })
    });
    
    let escaped = Helpers::escape_string(test_string);
    group.bench_function("unescape_string", |b| {
        b.iter(|| {
            let result = Helpers::unescape_string(black_box(&escaped));
            criterion::black_box(result)
        })
    });
    
    group.finish();
}

fn benchmark_search_operations(c: &mut Criterion) {
    use binary_format_parser::utils::helpers::Helpers;
    
    let mut group = c.benchmark_group("search_operations");
    
    let test_data = vec![0u8; 10000];
    let pattern = vec![0x42, 0x46, 0x4D, 0x54]; // "BFMT"
    
    group.bench_function("boyer_moore_search", |b| {
        b.iter(|| {
            let result = Helpers::boyer_moore_search(black_box(&test_data), black_box(&pattern));
            criterion::black_box(result)
        })
    });
    
    group.bench_function("find_all_occurrences", |b| {
        b.iter(|| {
            let result = Helpers::find_all_occurrences(black_box(&test_data), black_box(&pattern));
            criterion::black_box(result)
        })
    });
    
    group.finish();
}

criterion_group!(
    benches,
    benchmark_parsing,
    benchmark_validation_levels,
    benchmark_crc_validation,
    benchmark_header_parsing,
    benchmark_metadata_parsing,
    benchmark_crc_calculation,
    benchmark_bit_operations,
    benchmark_string_operations,
    benchmark_search_operations
);

criterion_main!(benches);
