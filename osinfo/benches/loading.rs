//! Benchmarks for database loading performance.

use criterion::{Criterion, black_box, criterion_group, criterion_main};
use osinfo::Loader;
use std::time::Duration;

fn bench_load_default(c: &mut Criterion) {
    let mut group = c.benchmark_group("loading");
    group.sample_size(10);
    group.measurement_time(Duration::from_secs(20));

    group.bench_function("load_default", |b| {
        b.iter(|| {
            let mut loader = Loader::new();
            loader.load_default().unwrap();
            black_box(loader.into_database())
        })
    });

    group.finish();
}

fn bench_load_components(c: &mut Criterion) {
    let mut group = c.benchmark_group("components");
    group.sample_size(20);
    group.measurement_time(Duration::from_secs(10));

    group.bench_function("load_system_xml", |b| {
        b.iter(|| {
            let mut loader = Loader::new();
            loader.load_system().unwrap();
            black_box(loader.into_database())
        })
    });

    group.bench_function("load_pci_ids", |b| {
        b.iter(|| {
            let mut loader = Loader::new();
            loader.load_pci_ids().unwrap();
            black_box(loader.into_database())
        })
    });

    group.bench_function("load_usb_ids", |b| {
        b.iter(|| {
            let mut loader = Loader::new();
            loader.load_usb_ids().unwrap();
            black_box(loader.into_database())
        })
    });

    group.finish();
}

criterion_group!(benches, bench_load_default, bench_load_components,);
criterion_main!(benches);
