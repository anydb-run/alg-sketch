# Streaming Frequency Estimation

`freq_sketch` estimates the occurrence count of byte keys in fixed space. It does not store raw keys, supports writing a duplicate count in a single call, and can merge different shards under the same configuration.

## Usage

The example counts the occurrences of the same product across two shards.

```rust
use freq_sketch::Sketch;

fn main() {
  let mut left = Sketch::<2048, 4>::default();
  left.add(b"apple", 7);
  let mut right = Sketch::default();
  right.add(b"apple", 3);
  left.merge(&right);
  assert_eq!(left.total(), 10);
  assert_eq!(left.estimate(b"apple"), 10);
}
```

## Parameter Selection

- `Sketch<W, D>` consists of D rows, each with W unsigned counters, occupying 4 × W × D bytes of counter space. Row width must be a power of two greater than one; row count must be positive. All row indices together use at most 64 bits; sizes are checked at compile time.
- `add` and `estimate` hash the key only once. Each row selects slots using non-overlapping bit segments; a query takes the minimum count across all rows. Hash collisions may cause overestimation. With a fixed row count, increasing row width generally reduces collisions.
- `add_hash` and `estimate_hash` reuse an existing uniform hash. Sequential numbering cannot be used directly as a hash. All shards, queries, and updates must use the same encoding, hash algorithm, and seed.
- `merge` accumulates per slot; weights for the same key across shards are summed. Merging duplicates causes double counting. Once a slot reaches `u32::MAX`, it stops growing; frequencies exceeding that value may be underestimated. `total` independently accumulates total weight and stops growing at `u64::MAX`.

Updates and queries each access D slots; merging traverses the entire counter table.

## Save and Restore

`write` appends the total weight, counter width, and grouped counters to a byte buffer. Every eight slots use one byte to mark nonzero positions; only nonzero values are written, and the entire table uses one- to four-byte little-endian encoding chosen according to the maximum value.

`read` reads a complete snapshot and validates the length and each row's weight. Once counters saturate, row sums may fall below the total weight. The caller is responsible for recording the snapshot boundaries and keeping the row count, row width, key encoding, and hash algorithm consistent. After restoration, updates and merges can still continue.
