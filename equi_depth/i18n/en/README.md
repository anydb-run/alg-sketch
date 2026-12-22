# Equi-depth histogram

`equi_depth` compresses numeric samples into ordered buckets for estimating single-point density, range proportions, and merged-shard statistics. Each bucket records its upper bound and count; the histogram stores the minimum value separately.

## Merging shards

```rust
use core::num::NonZeroUsize;
use equi_depth::{Error, Histogram};

fn main() -> Result<(), Error> {
  let limit = NonZeroUsize::new(4).unwrap();
  let a = Histogram::from_sorted(&[1.0, 2.0, 3.0], limit);
  let b = Histogram::build(vec![4.0, 2.0, 2.0], limit);
  let hist = a.merge(&b, limit)?;
  assert_eq!(hist.total(), 6);
  assert_eq!(hist.lower(), Some(1.0));
  Ok(())
}
```

## Choosing the interface

- `build` accepts unsorted samples, strips non-finite values, and sorts in place. `from_sorted` borrows an already ascending-sorted collection of finite samples. Identical upper bounds are merged; the actual bucket count may fall below the limit.
- `merge` advances two cursors sequentially by upper bound. Within a bucket it estimates the cumulative count under a uniform distribution, then computes adjacent differences. Merging time scales linearly with the number of input buckets; only the result space is allocated. The total count is preserved; re-bucketing loses precision, and merge order may affect the distribution.
- `selectivity_eq` binary-searches for the bucket containing a value. A single-point bucket matches only that point; out-of-range values fall back to the edge bucket's density. `selectivity_range` estimates the coverage proportion of a closed interval; a missing end denotes an unbounded side.
- Use `lower()` and `bucket_li()` to read the minimum value and buckets. Create an empty histogram with `Histogram::default()`. When restoring a non-empty histogram, `restore` validates that upper bounds are strictly increasing, counts are positive, and the total does not overflow.
