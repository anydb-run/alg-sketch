# Ordinal Key Histogram

`ord_histogram` handles orderable keys. A single sort yields the frequency, original position, and key-order correlation coefficient for each key, and supports building histograms with varying bucket counts. Suitable for byte strings, integers, and composite keys.

## Usage

Identical keys always land in the same bucket. Even when a hotspot straddles a target bucket boundary, its full frequency is preserved.

```rust
use std::{
  num::NonZeroUsize,
  ops::Bound::{Included, Unbounded},
};

use ord_histogram::Ranked;

fn main() {
  let data = Ranked::new(vec![3, 1, 2, 2, 2]);
  let hist = data.histogram(NonZeroUsize::new(2).unwrap());
  assert_eq!(hist.selectivity_eq(&2), 0.6);
  assert_eq!(hist.selectivity_range(Included(&2), Unbounded), 0.8);
  assert_eq!(data.into_counts(), [(1, 1), (2, 3), (3, 1)]);
}
```

## Estimation Method

- `Ranked::new` sorts by key, taking the average rank for ties. Frequencies are compressed in the same buffer, and covariance is accumulated per group. Correlation coefficients for empty samples and constants default to one by convention.
- `histogram` adjusts the target based on remaining row count and bucket count; each bucket retains at least one distinct key. Each bucket records the boundary keys with their frequencies, cumulative row count, and the number of distinct values within the bucket.
- `selectivity_eq` locates a bucket via binary search. Endpoint frequencies within a bucket are exact; gaps between buckets return zero. Other keys within a bucket use the mean frequency after excluding the two endpoints, which may overestimate selectivity for nonexistent keys.
- `selectivity_range` uses `Bound` to distinguish open and closed intervals; two binary searches suffice. Full buckets and known endpoints use actual row counts. When only key ordering is available, intra-bucket distance cannot be inferred: a single unknown boundary takes the internal mid-rank, and two distinct boundaries within the same bucket are estimated as the expected span under a uniform-position assumption. Skewed or narrow ranges warrant increasing the bucket count or retaining exact counts.

## Memory & Complexity

Sorting the sample takes O(n log n); post-sort bucketing is linear in the number of distinct keys. The histogram copies only boundary keys; queries take O(log b) where b is the bucket count. `into_counts` moves the sorted buffer. `retain_frequent` selects before sorting, keeping a prefix by descending frequency and ascending key on ties. Both preserve the original capacity; shrink on demand when retaining small results long-term.

## Aggregated frequencies

When strictly increasing keys already carry positive-integer frequencies, construct the histogram directly with `Histogram::from_counts`. Runtime grows linearly with the number of distinct keys and does not expand by weight. Out-of-order keys, duplicate keys, zero weights, or total-count overflow all return `None`.

`compact_counts` merges the weights of adjacent keys into the largest key in each group in place, suitable for limiting the storage used by range statistics. When capacity exceeds one, the smallest and largest keys are retained with the total weight unchanged. The return value is the maximum cumulative row-count error introduced by this round of merging. Multiple compaction passes require accumulating the error bound. Compacted weights must not be used as exact per-key frequencies.
