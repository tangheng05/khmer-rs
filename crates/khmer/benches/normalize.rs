use std::path::Path;

use criterion::{criterion_group, criterion_main, Criterion, Throughput};

fn corpus() -> Option<Vec<String>> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus/km.txt");
    let text = std::fs::read_to_string(path).ok()?;
    Some(text.lines().take(10_000).map(str::to_owned).collect())
}

fn bench(c: &mut Criterion) {
    let Some(lines) = corpus() else {
        eprintln!("corpus/km.txt is missing; run `uv run python tools/corpus/fetch.py` first");
        return;
    };
    let bytes: usize = lines.iter().map(String::len).sum();
    let mut group = c.benchmark_group("corpus");
    group.throughput(Throughput::Bytes(bytes as u64));
    group.bench_function("normalize", |b| {
        b.iter(|| {
            lines
                .iter()
                .map(|l| khmer::normalize(l).len())
                .sum::<usize>()
        })
    });
    group.bench_function("check", |b| {
        b.iter(|| {
            lines
                .iter()
                .map(|l| khmer::check(l, khmer::Lang::Km).len())
                .sum::<usize>()
        })
    });
    group.bench_function("fold", |b| {
        b.iter(|| {
            lines
                .iter()
                .map(|l| khmer::fold(l, Default::default()).len())
                .sum::<usize>()
        })
    });
    group.finish();
}

criterion_group!(benches, bench);
criterion_main!(benches);
