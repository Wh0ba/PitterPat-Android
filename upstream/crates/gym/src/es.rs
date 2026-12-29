use crate::course::{Report, Rng, run};
use pitterpat_core::policy::{PARAMS, Policy};
use pitterpat_core::sim::Body;
use std::sync::atomic::{AtomicUsize, Ordering};

const PAIRS: usize = 96;
const EPISODES: usize = 3;
const NOISE: f32 = 0.05;
const RATE: f32 = 0.02;

pub fn train(
    body: &Body,
    generations: usize,
    seed: u64,
    mut watch: impl FnMut(usize, &Policy, Report),
) -> Policy {
    let mut rng = Rng::new(seed);
    let mut mean: Vec<f32> = (0..PARAMS).map(|_| rng.normal() * 0.06).collect();
    let (mut m, mut v) = (vec![0.0f32; PARAMS], vec![0.0f32; PARAMS]);
    let mut average = mean.clone();
    let mut best = (f32::MIN, mean.clone());
    for generation in 0..generations {
        let progress = generation as f32 / generations as f32;
        let noise = NOISE * (1.0 - 0.6 * progress);
        let rate = RATE * (1.0 - 0.85 * progress);
        let base = seed.wrapping_mul(1_000_003) + generation as u64 * 7919;
        let results = parallel(PAIRS, |i| {
            let eps = perturbation(base + i as u64);
            [1.0f32, -1.0].map(|sign| {
                let w = mean.iter().zip(&eps).map(|(m, e)| m + e * noise * sign).collect();
                let policy = Policy::new(w);
                (0..EPISODES).map(|e| run(body, &policy, base ^ (e as u64 + 1) << 32).score).sum::<f32>()
            })
        });
        let mut order: Vec<(f32, usize)> =
            results.iter().flatten().enumerate().map(|(i, s)| (*s, i)).collect();
        order.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut rank = vec![0.0f32; PAIRS * 2];
        for (r, (_, i)) in order.iter().enumerate() {
            rank[*i] = r as f32 / (PAIRS * 2 - 1) as f32 - 0.5;
        }
        let mut grad = vec![0.0f32; PARAMS];
        for i in 0..PAIRS {
            let w = rank[i * 2] - rank[i * 2 + 1];
            for (g, e) in grad.iter_mut().zip(perturbation(base + i as u64)) {
                *g += w * e;
            }
        }
        let t = generation as i32 + 1;
        for i in 0..PARAMS {
            let g = grad[i] / (PAIRS as f32 * noise) - 0.005 * mean[i];
            m[i] = 0.9 * m[i] + 0.1 * g;
            v[i] = 0.99 * v[i] + 0.01 * g * g;
            let mh = m[i] / (1.0 - 0.9f32.powi(t));
            let vh = v[i] / (1.0 - 0.99f32.powi(t));
            mean[i] += rate * mh / (vh.sqrt() + 1e-6);
            average[i] += (mean[i] - average[i]) * 0.1;
        }
        let policy = Policy::new(average.clone());
        let report = Report::mean(parallel(32, |i| run(body, &policy, 0xE7A1 + i as u64)));
        if report.score > best.0 {
            best = (report.score, average.clone());
        }
        watch(generation, &policy, report);
    }
    Policy::new(best.1)
}

fn perturbation(seed: u64) -> Vec<f32> {
    let mut rng = Rng::new(seed ^ 0xA5A5_5A5A);
    (0..PARAMS).map(|_| rng.normal()).collect()
}

fn parallel<T: Send>(n: usize, work: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let next = AtomicUsize::new(0);
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let mut out: Vec<(usize, T)> = std::thread::scope(|s| {
        let handles: Vec<_> = (0..threads)
            .map(|_| {
                s.spawn(|| {
                    let mut mine = Vec::new();
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        if i >= n {
                            return mine;
                        }
                        mine.push((i, work(i)));
                    }
                })
            })
            .collect();
        handles.into_iter().flat_map(|h| h.join().expect("worker finished")).collect()
    });
    out.sort_by_key(|(i, _)| *i);
    out.into_iter().map(|(_, t)| t).collect()
}
