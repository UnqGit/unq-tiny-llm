use std::time::Duration;

use criterion::{Criterion, black_box, criterion_group, criterion_main};

use unq_tiny_llm::{
    loader::{DataLoadResult, load_data}, tokenizer::{bpe::serialization::load_tokenizer, encoding},
};

static DATA_SIZES: &[usize] = &[
    1_000,
    10_000,
    100_000,
    250_000,
    500_000,
    1_000_000,
];

fn benchmark_encoder(c: &mut Criterion) {
    let text = load_data("data/dataset/books/fiction/game_of_thrones/1 - A Game of Thrones.txt")
        .expect("Unable to load data for encoding");

    let DataLoadResult { contents, .. } = text;
    let base_content = contents.join("\n\0\n");
    let tokenizer =
        load_tokenizer("data/training/tokenizer.json").expect("Unable to open tokenizer file");

    let mut naive_group = c.benchmark_group("Encoding/Sequence");
    naive_group
        .sample_size(20)
        .measurement_time(Duration::from_secs(5))
        .warm_up_time(Duration::from_secs(3));
    for &data_size in DATA_SIZES {
        let boundary = base_content.floor_char_boundary(data_size);
        let text = &base_content[..boundary];
        naive_group.bench_function(format!("{data_size}B"), |b| {
            b.iter(|| {
                let _ = encoding::sequence::encode(black_box(text), black_box(&tokenizer), None);
            });
        });
    }
    naive_group.finish();
    
    let mut parallel_group = c.benchmark_group("Encoding/Parallel");
    parallel_group
        .sample_size(20)
        .measurement_time(Duration::from_secs(5))
        .warm_up_time(Duration::from_secs(3));
    for &data_size in DATA_SIZES {
        let boundary = base_content.floor_char_boundary(data_size);
        let text = &base_content[..boundary];
        parallel_group.bench_function(format!("{data_size}B"), |b| {
            b.iter(|| {
                let _ = encoding::parallel::encode(black_box(text), black_box(&tokenizer), None);
            });
        });
    }
    parallel_group.finish();

    let mut min_merge_group = c.benchmark_group("Encoding/MinMerge");
    min_merge_group
        .sample_size(20)
        .measurement_time(Duration::from_secs(5))
        .warm_up_time(Duration::from_secs(3));
    for &data_size in DATA_SIZES {
        let boundary = base_content.floor_char_boundary(data_size);
        let text = &base_content[..boundary];
        min_merge_group.bench_function(format!("{data_size}B"), |b| {
            b.iter(|| {
                let _ = encoding::min_merge::encode(black_box(text), black_box(&tokenizer), None);
            });
        });
    }
    min_merge_group.finish();
}

criterion_group!(benches, benchmark_encoder);
criterion_main!(benches);
