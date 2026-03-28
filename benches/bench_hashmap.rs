use criterion::{criterion_group, criterion_main, Criterion};
use std::hash::RandomState;
use std::hint::black_box;

use getrandom::fill;

use std::collections::{HashMap, HashSet};
use xor_hasher::XorHashBuilder;

fn random_arrays() -> Vec<[u8; 32]> {
    let mut vec_out = Vec::with_capacity(1024);
    for _ in 0..1024 {
        let mut rand_val = [0x00; 32];
        fill(&mut rand_val).unwrap();
        vec_out.push(rand_val);
    }
    vec_out
}

fn bench_hashset(c: &mut Criterion) {
    let random_vals = random_arrays();
    c.bench_function("hashset_ref", |b| b.iter(|| {
        HashSet::<[u8; 32], RandomState>::from_iter(black_box(random_vals.clone()));
    }));

    c.bench_function("hashset_xor", |b| b.iter(|| {
        HashSet::<[u8; 32], XorHashBuilder>::from_iter(black_box(random_vals.clone()));
    }));
}
fn bench_hashmap(c: &mut Criterion) {
    let random_vals = random_arrays().into_iter()
        .enumerate()
        .map(|(k, v)| (v, k));
    c.bench_function("hashmap_ref", |b| b.iter(|| {
        HashMap::<[u8; 32], usize, RandomState>::from_iter(black_box(random_vals.clone()));
    }));

    c.bench_function("hashmap_xor", |b| b.iter(|| {
        HashMap::<[u8; 32], usize, XorHashBuilder>::from_iter(black_box(random_vals.clone()));
    }));
}

criterion_group!(benches, bench_hashset, bench_hashmap);
criterion_main!(benches);
