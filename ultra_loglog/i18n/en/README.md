# ultra_loglog

An UltraLogLog cardinality estimation library with `no_std` and `alloc` support, implementing the 8-bit register encoding and closed-form FGRA estimator proposed by Otmar Ertl at VLDB 2024.

Uses [fearless_simd](https://crates.io/crates/fearless_simd) for vectorized register merging, [libm](https://crates.io/crates/libm) for std-free math, and [ihash](https://crates.io/crates/ihash) for the default byte hash.

## Benchmarks

The following are measured results from benchmark runs in release builds on Apple Silicon.

Merge throughput (vectorized vs. scalar reference):

- `p=10` (1024-byte register): vectorized `91.5 ns` (`11.19 GB/s`), scalar `941.9 ns`, speedup `10.30x`
- `p=12` (4096-byte register): vectorized `370.9 ns` (`11.04 GB/s`), scalar `4150.9 ns`, speedup `11.19x`
- `p=14` (16384-byte register): vectorized `1488.4 ns` (`11.01 GB/s`), scalar `26190.1 ns`, speedup `17.60x`

Single and 4-way unrolled batch insertion throughput (1M random 64-bit hashes):

- `p=10`: single `1.75 ns/op` (`570.5 M/s`), batch `1.59 ns/op` (`630.5 M/s`)
- `p=12`: single `2.32 ns/op` (`431.2 M/s`), batch `2.16 ns/op` (`463.4 M/s`)
- `p=14`: single `3.79 ns/op` (`263.6 M/s`), batch `3.44 ns/op` (`290.7 M/s`)

Accuracy (cardinality `100000`, 256 independent trials):

- `p=10` (1024 bytes): mean bias `-0.034%`, measured relative standard error `2.304%`, theoretical `2.444%`, same-size HyperLogLog theoretical `3.250%`
- `p=12` (4096 bytes): mean bias `-0.162%`, measured relative standard error `1.200%`, theoretical `1.222%`, same-size HyperLogLog theoretical `1.625%`

## Features

- Precision is constrained to `4..=20`; out-of-range values or precision mismatches explicitly return an error
- Each byte register is encoded as `(k << 2) | h`, where `0` denotes an empty slot, the high 6 bits record the primary rank, and the low 2 bits record secondary history
- Insertion and merging share the same register transition rules, satisfying commutativity, associativity, and idempotency
- The merge kernel uses branchless vector instructions and is byte-for-byte equivalent to the scalar reference
- Built-in serialization format with magic number, version, reserved fields, and register validity checks; supports zero-copy borrowed views for direct estimation
- Purely safe Rust implementation with zero `unsafe`

## Usage

```rust
use ultra_loglog::{UltraLogLog, UltraLogLogRef};

fn main() {
  let mut left = UltraLogLog::new(12).expect("valid precision");
  let mut right = UltraLogLog::new(12).expect("valid precision");

  // Write overlapping key sets into two independent sketches.
  for id in 0..50_000u64 {
    let key = format!("user:{id}");
    left.add_key(key.as_bytes());
  }
  for id in 25_000..75_000u64 {
    let key = format!("user:{id}");
    right.add_key(key.as_bytes());
  }

  let est_left = left.estimate();
  let est_right = right.estimate();

  // Merge registers using the vectorized kernel.
  left.merge(&right).expect("matching precision");
  let est_merged = left.estimate();

  // Serialize and validate/read via a zero-copy borrowed view.
  let raw = left.to_bytes();
  let view = UltraLogLogRef::from_bytes(&raw).expect("valid bytes");
  assert_eq!(view.precision(), left.precision());
  assert_eq!(view.as_bytes(), left.as_bytes());

  println!(
    "p={} reg_bytes={} serialized_bytes={}",
    left.precision(),
    left.len(),
    raw.len()
  );
  println!(
    "left={est_left:.1} (actual=50000) right={est_right:.1} (actual=50000) merged={est_merged:.1} (actual=75000)"
  );
}
```

## API

- `MIN_PRECISION`, `MAX_PRECISION`, `HEADER_LEN`: precision bounds and serialization header length constants
- `UltraLogLog`: mutable cardinality sketch, providing `new`, `add_hash`, `add_key`, `add_hash_batch`, `merge`, `estimate`, `precision`, `len`, `is_empty`, `clear`, `as_bytes`, `to_bytes`, `from_bytes`, `as_ref`
- `UltraLogLogRef`: zero-copy read-only view over serialized bytes, providing `from_bytes`, `precision`, `estimate`, `as_bytes`, `is_empty`
- `merge_bytes`: in-place register byte merge based on vector instructions
- `merge_bytes_scalar`, `merge_reg_scalar`: scalar reference merge functions for equivalence validation and comparative benchmarks
- `Error`: error enum returned on parameter validation, merge, or deserialization failure; implements `Display` and `core::error::Error`
