//! Benchmarks for CPU scheduling algorithms

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use quantum_queue::cpu::{algorithms::SchedulerType, models::Process, utils};

fn benchmark_fcfs(c: &mut Criterion) {
    let processes = utils::generate_random_processes(20, 50, 100);

    c.bench_function("fcfs_20_processes", |b| {
        b.iter(|| {
            let scheduler = SchedulerType::FCFS.create(None);
            scheduler.schedule(black_box(&processes))
        })
    });
}

fn benchmark_round_robin(c: &mut Criterion) {
    let processes = utils::generate_random_processes(20, 50, 100);

    c.bench_function("round_robin_20_processes", |b| {
        b.iter(|| {
            let scheduler = SchedulerType::RoundRobin.create(Some(5));
            scheduler.schedule(black_box(&processes))
        })
    });
}

fn benchmark_sjf(c: &mut Criterion) {
    let processes = utils::generate_random_processes(20, 50, 100);

    c.bench_function("sjf_20_processes", |b| {
        b.iter(|| {
            let scheduler = SchedulerType::SJF.create(None);
            scheduler.schedule(black_box(&processes))
        })
    });
}

fn benchmark_srt(c: &mut Criterion) {
    let processes = utils::generate_random_processes(20, 50, 100);

    c.bench_function("srt_20_processes", |b| {
        b.iter(|| {
            let scheduler = SchedulerType::SRT.create(None);
            scheduler.schedule(black_box(&processes))
        })
    });
}

criterion_group!(
    benches,
    benchmark_fcfs,
    benchmark_round_robin,
    benchmark_sjf,
    benchmark_srt
);
criterion_main!(benches);
