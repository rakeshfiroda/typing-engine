//! Typical and long tests.
use criterion::{Criterion, criterion_group, criterion_main};
use std::{hint::black_box, time::Duration};
use typing_engine::{Attempt, Language, Preset, score};

fn passage(words: usize) -> String {
    (0..words)
        .map(|i| format!("w{}rd{}", i * 7 % 311, i * 13 % 97))
        .collect::<Vec<_>>()
        .join(" ")
}

fn bench(c: &mut Criterion) {
    let profile = Preset::SscCgl.profile(Language::English);
    for words in [400, 2_000] {
        let text = passage(words);
        let typed = text.replace("w7r", "wr7").replacen("w14rd", "", 5);
        let attempt = Attempt::new(&text, &typed, Duration::from_secs(900));
        c.bench_function(&format!("score/{words}_words"), |b| {
            b.iter(|| score(black_box(&attempt), &profile));
        });
    }
}

criterion_group!(benches, bench);
criterion_main!(benches);
