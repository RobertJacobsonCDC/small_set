# small_set

This repo compares several small, cache-friendly Rust implementations of tiny maps and sets optimized for small sizes.

This crate provides two lightweight containers:

- `SmallSet<T>` — an inline-first set optimized for a small number of elements.
- `SmallMap<K, V>` — an inline-first map optimized for a small number of key/value pairs.

They are implemented on top of `smallvec` and designed to be faster than `std::collections::HashSet`/`HashMap` for very small collections (see benchmarks in `data.md`).

## Highlights

- Inline storage for up to 4 entries (uses `smallvec` internally).
- Simple, allocation-friendly API compatible with common set/map operations.
- Small, no-dependency abstraction useful for hot-path temporary containers.

## Usage

This code is intended for benchmarking different experimental implementations, not for production use. You are welcome to use the code in your own projects, but it would probably be best to copy and paste it into a new crate.

## Benchmarks

Benchmarks are in `benches/set_map_bench.rs` using `criterion`. The included `data.md` contains sample benchmark outputs comparing `SmallSet`/`SmallMap` against `rustc_hash::FxHashSet`/`FxHashMap`.

Summary (from `data.md`):

- Small containers create and insert much faster than hash-backed containers when the number of elements is tiny (creation and insert times are often an order of magnitude faster).
- Lookup (`get`/`contains`) performance is comparable between small containers and hashed containers for very small sizes; behavior depends on the specialization of inlining and unrolling.

If you'd like to run the benchmarks locally:

```bash
cargo bench
```

Note: `criterion` and the bench harness are configured in `Cargo.toml`.

## Build & test

To build and run the unit tests:

```bash
cargo build
cargo test
```

The repository includes unit tests for the main behavior of both `SmallSet` and `SmallMap`.

## Contribution

This repo houses experimental code. Nonetheless, contributions are welcome.
If you want to propose changes or improvements, please open an issue or a pull
request with a short description and benchmark results where appropriate.

Small, safe optimizations (e.g., tuning inline capacity or improving micro-ops) are especially valuable.

If you know of a better data structure or algorithm, feel free to let me know in an issue.

## Authorship, Attribution, and License

Copyright © 2025 Robert Jacobson. This software is distributed under the terms
of the [MIT license](LICENSE-MIT) or the [Apache 2.0 license](LICENSE-APACHE) at
your preference.
