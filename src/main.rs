use noisy_float::prelude::*;
use rand::prelude::*;
use std::collections::HashMap;
#[derive(Debug, Clone, Copy)]
enum Policy {
    NMW,
    DiscretizedNMW(f64),
    DistanceAlpha(f64),
}
impl Policy {
    fn prep(&self, queue: &mut Vec<Job>, counts: &HashMap<CountsKey, usize>) {
        match self {
            Policy::NMW => queue.sort_by_key(|job| {
                n64(counts[&CountsKey::Float(n64(job.resources))] as f64 / job.resources)
            }),
            Policy::DiscretizedNMW(disc) => queue.sort_by_key(|job| {
                n64(
                    counts[&CountsKey::Int((job.resources / disc).floor() as u64)] as f64
                        / job.resources,
                )
            }),
            Policy::DistanceAlpha(_) => todo!(),
        }
        todo!()
    }
    fn serve(&self, queue: &Vec<Job>, counts: &HashMap<CountsKey, usize>) -> ServiceIndices {
        todo!()
    }
    fn update_counts_removal(&self, counts: &mut HashMap<CountsKey, usize>, job: &Job) {
        todo!()
    }
    fn update_counts_arrival(&self, counts: &mut HashMap<CountsKey, usize>, job: &Job) {
        todo!()
    }
}

#[derive(Debug, Clone, Copy, Hash, Eq, PartialEq)]
enum CountsKey {
    Float(N64),
    Int(u64),
}

enum ServiceIndices {
    Range(usize),
}
impl ServiceIndices {
    fn count(&self) -> usize {
        match self {
            ServiceIndices::Range(limit) => *limit,
        }
    }
    fn nth(&self, pos: usize) -> Option<usize> {
        match self {
            ServiceIndices::Range(limit) => {
                if pos < *limit {
                    Some(pos)
                } else {
                    None
                }
            }
        }
    }
}

#[derive(Debug)]
struct Job {
    resources: f64,
}

#[derive(Debug, Clone, Copy)]
enum Dist {
    Uniform(f64, f64),
}
impl Dist {
    fn sample<R: Rng>(&self, rng: &mut R) -> f64 {
        match self {
            Dist::Uniform(low, high) => rng.random_range(*low..*high),
        }
    }
    fn mean(&self) -> f64 {
        match self {
            Dist::Uniform(low, high) => (low + high) / 2.0,
        }
    }
}

fn sim(dist: Dist, policy: Policy, num_jobs: usize, rho: f64, seed: u64) -> f64 {
    let mut queue: Vec<Job> = vec![];
    let mut counts = HashMap::new();
    let mut total_number = 0;
    let mut num_arrivals = 0;
    let mut rng = StdRng::seed_from_u64(seed);
    let lambda = rho / dist.mean();
    while num_arrivals < num_jobs {
        policy.prep(&mut queue, &counts);
        let service_indices = policy.serve(&queue, &counts);
        let num_in_service = service_indices.count();
        let next_event: f64 = rng.random_range(0.0..num_in_service as f64 + lambda);
        if next_event < num_in_service as f64 {
            let completion_index = service_indices
                .nth(next_event.floor() as usize)
                .expect("Sampling");
            let removed_job = queue.remove(completion_index);
            policy.update_counts_removal(&mut counts, &removed_job);
        } else {
            total_number += queue.len();
            num_arrivals += 1;
            let new_job = Job {
                resources: dist.sample(&mut rng),
            };
            policy.update_counts_arrival(&mut counts, &new_job);
            queue.push(new_job);
        }
    }
    total_number as f64 / num_arrivals as f64
}

fn main() {
    let dist = Dist::Uniform(0.0, 1.0);
    let policy = Policy::DiscretizedNMW(0.1);
    let num_jobs = 1_000;
    let rho = 0.9;
    let seed = 0;
    let mean_number = sim(dist, policy, num_jobs, rho, seed);
    println!("{mean_number}");
}
