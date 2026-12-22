# Streaming distinct counting

`sampled_ndv` accepts uniformly distributed 64-bit hashes and retains a sample up to the capacity limit. Suitable for sharded counting of visitors, index keys, or event types.

## Usage

Two shards share some keys. After merging, each hash is counted only once.

```rust
use sampled_ndv::Sketch;

fn main() {
  let mut left = Sketch::<1024>::default();
  let mut right = Sketch::<1024>::default();
  for key in 0_u64..500 {
    left.insert(ihash::hash64(&key.to_le_bytes()));
  }
  for key in 250_u64..750 {
    right.insert(ihash::hash64(&key.to_le_bytes()));
  }
  left.merge(&right);
  assert_eq!(left.ndv(), 750);
}
```

## Accuracy and merging

Before the capacity is first exceeded, the result equals the number of distinct hashes. Hash collisions merge distinct keys. After exceeding the limit, the requirement for consecutive trailing zeros is gradually raised, and the cardinality is estimated by multiplying the retained count by the reciprocal of the sampling rate. When the capacity is very small, the sample may be empty and the result may also be zero. Do not directly input sequential numbers.

Shards share the same capacity, key encoding, hash algorithm, and seed. `merge` adopts the stricter sampling condition before deduplicating. Repeatedly merging the same sample does not double-count.

Use `mask()` and `sample()` to save state; iteration order is not fixed. `Sketch::restore` rejects snapshots with non-contiguous low-bit masks, duplicate hashes, hashes that do not meet the sampling condition, or entries exceeding capacity. The caller is responsible for recording the algorithm, seed, and capacity.
