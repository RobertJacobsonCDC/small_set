use criterion::{black_box, criterion_group, criterion_main, Criterion};
use rand::{seq::SliceRandom, rng};
pub use rustc_hash::FxHashMap as HashMap;
pub use rustc_hash::FxHashSet as HashSet;
use small_set::SmallSet;
use small_set::SmallMap;

const ELEMENT_COUNT: u32 = 4;

fn bench_small_set(c: &mut Criterion) {
  // Create a vector with numbers from 1 to `ELEMENT_COUNT` in random order.
  let mut numbers: Vec<u32> = (1..=ELEMENT_COUNT).collect();
  let mut rng = rng();
  numbers.shuffle(&mut rng);

  c.bench_function("SmallSet creation", |b| {
    let mut container = Vec::with_capacity(ELEMENT_COUNT as usize);
    b.iter(|| {
      for _ in 0..ELEMENT_COUNT {
        let mut set = SmallSet::new();
        set.insert(1u32);
        container.push(set);
      }
      container.clear();
    })
  });

  c.bench_function("HashSet creation", |b| {
    let mut container = Vec::with_capacity(ELEMENT_COUNT as usize);
    b.iter(|| {
      for _ in 0..ELEMENT_COUNT {
        let mut set = HashSet::default();
        set.insert(1u32);
        container.push(set);
      }
      container.clear();
    })
  });

  c.bench_function("SmallSet insert", |b| {
    let mut set = SmallSet::new();
    b.iter(|| {
      for n in numbers.iter() {
        black_box(set.insert(*n));
      }
      set.clear();
    })
  });

  c.bench_function("HashSet insert", |b| {
    let mut set = HashSet::default();
    b.iter(|| {
      for n in numbers.iter() {
        black_box(set.insert(*n));
      }
      set.clear();
    })
  });

  c.bench_function("SmallSet contains", |b| {
    let mut set = SmallSet::new();
    for n in numbers[..(ELEMENT_COUNT/2) as usize].iter() {
      set.insert(*n);
    }
    // set.clear();
    b.iter(|| {
      for n in 0..ELEMENT_COUNT {
        black_box(set.contains(&n));
      }
    })
  });

  c.bench_function("HashSet contains", |b| {
    let mut set = HashSet::default();
    for n in numbers[..(ELEMENT_COUNT/2) as usize].iter() {
      set.insert(*n);
    }
    // set.clear();
    b.iter(|| {
      for n in 0..ELEMENT_COUNT {
        black_box(set.contains(&n));
      }
    })
  });
}

fn bench_small_map(c: &mut Criterion) {
  // Create a vector with numbers from 1 to 100
  let mut numbers: Vec<u32> = (1..=ELEMENT_COUNT).collect();
  let mut rng = rng();
  numbers.shuffle(&mut rng);

  c.bench_function("SmallMap creation", |b| {
    let mut container = Vec::with_capacity(ELEMENT_COUNT as usize);
    b.iter(|| {
      for _ in 0..ELEMENT_COUNT {
        let mut set = SmallMap::new();
        set.insert(1u32, 2u32);
        container.push(set);
      }
      container.clear();
    })
  });

  c.bench_function("HashMap creation", |b| {
    let mut container = Vec::with_capacity(ELEMENT_COUNT as usize);
    b.iter(|| {
      for _ in 0..ELEMENT_COUNT {
        let mut set = HashMap::default();
        set.insert(1u32, 2u32);
        container.push(set);
      }
      container.clear();
    })
  });

  c.bench_function("SmallMap insert", |b| {
    let mut map = SmallMap::new();
    b.iter(|| {
      for (m, n) in numbers.iter().enumerate() {
        black_box(map.insert(*n, m));
      }
      map.clear();
    })
  });

  c.bench_function("HashMap insert", |b| {
    let mut map = HashMap::default();
    b.iter(|| {
      for (m, n) in numbers.iter().enumerate() {
        black_box(map.insert(*n, m));
      }
      map.clear();
    })
  });

  // Search for 100 numbers only half of which exist
  c.bench_function("SmallMap get", |b| {
    let mut map = SmallMap::new();
    for (m, n) in numbers[..(ELEMENT_COUNT/2) as usize].iter().enumerate() {
      map.insert(m as u32, *n);
    }
    b.iter(|| {
      for n in numbers.iter() {
        black_box(map.get(&n));
      }
    })
  });

  c.bench_function("HashMap get", |b| {
    let mut map = HashMap::default();
    for (m, n) in numbers[..(ELEMENT_COUNT/2) as usize].iter().enumerate() {
      map.insert(m as u32, *n);
    }
    b.iter(|| {
      for n in numbers.iter() {
        black_box(map.get(&n));
      }
    })
  });
}

criterion_group!(benches, bench_small_set, bench_small_map);
criterion_main!(benches);
