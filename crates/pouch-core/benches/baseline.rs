//! Synthetic byte summation for verifying the benchmark infrastructure.

use std::hint::black_box;

use criterion::{BenchmarkId, Criterion, PlottingBackend, Throughput};

// Input sizes in bytes paired with the expected sums of their byte ramps.
const WORKLOADS: [(usize, u64); 3] = [(64, 2_016), (1_024, 130_560), (16_384, 2_088_960)];

fn byte_sum(bytes: &[u8]) -> u64 {
    bytes.iter().copied().map(u64::from).sum()
}

fn main() {
    let mut criterion = Criterion::default()
        .plotting_backend(PlottingBackend::Plotters)
        .configure_from_args();
    let mut group = criterion.benchmark_group("baseline");

    for (size, expected) in WORKLOADS {
        let input: Vec<_> = (0..=u8::MAX).cycle().take(size).collect();
        let bytes = input.as_slice();
        assert_eq!(byte_sum(bytes), expected);

        group.throughput(Throughput::Bytes(size as u64));
        group.bench_function(BenchmarkId::new("byte_sum", size), |bencher| {
            bencher.iter(|| black_box(byte_sum(black_box(bytes))));
        });
    }

    group.finish();
    criterion.final_summary();
}
