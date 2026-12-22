use std::iter::repeat;

use sampled_ndv::{Error, Sketch};

#[test]
fn sparse_low_bits() {
  let mut s = Sketch::<2>::default();
  for v in [0, 0, 1 << 45, 1 << 46] {
    s.insert(v);
  }
  assert_eq!(s.mask(), (1 << 46) - 1);
  assert_eq!(s.sample().len(), 2);
  assert_eq!(s.ndv(), 1 << 47);
  let mut edge = Sketch::<1>::default();
  edge.insert(1 << 63);
  edge.insert(0);
  assert_eq!(edge.ndv(), u64::MAX);
  assert_eq!(edge.sample().collect::<Vec<_>>(), [0]);
}

#[test]
fn invalid_snapshot() {
  type S = Sketch<2>;
  assert_eq!(S::restore(5, []), Err(Error::Mask));
  assert_eq!(S::restore(3, [1]), Err(Error::Hash));
  assert_eq!(S::restore(3, [4, 4]), Err(Error::Hash));
  assert_eq!(S::restore(0, [1, 2, 3]), Err(Error::Capacity));
  assert_eq!(
    Sketch::<{ usize::MAX }>::restore(0, repeat(1)),
    Err(Error::Hash)
  );
}

#[test]
fn empty_sample_preserves_stricter_mask() -> Result<(), Error> {
  type S = Sketch<1>;
  let mut empty = S::default();
  empty.insert(4);
  empty.insert(12);
  assert_eq!(empty.mask(), 7);
  assert_eq!(empty.sample().len(), 0);
  let mut loose = S::restore(1, [2])?;
  empty.merge(&loose);
  assert_eq!(empty, S::restore(7, [])?);
  loose.merge(&empty);
  assert_eq!(loose, empty);
  empty.merge(&S::restore(u64::MAX, [0])?);
  assert_eq!(empty.ndv(), u64::MAX);
  Ok(())
}

#[test]
fn sparse_partition_matches_exact_filter() -> Result<(), Error> {
  type S = Sketch<7>;
  let mut part: [S; 13] = Default::default();
  let mut hash_li = Vec::new();
  for i in 0_u64..4096 {
    let hash = ihash::hash64(&i.to_le_bytes()) << 32;
    hash_li.push(hash);
    let shard = i as usize % part.len();
    part[shard].insert(hash);
    part[(shard + 2) % 13].insert(hash);
    assert!(part[shard].sample().len() <= 7);
  }
  // Compute the least restrictive valid mask directly from all distinct hashes.
  hash_li.sort_unstable();
  hash_li.dedup();
  let mut mask = 0;
  while hash_li.len() > 7 {
    mask = (mask << 1) | 1;
    hash_li.retain(|hash| hash & mask == 0);
  }
  let expected = S::restore(mask, hash_li)?;
  let mut union = S::default();
  for shard in &part {
    union.merge(shard);
    assert!(union.sample().len() <= 7);
  }
  assert_eq!(union, expected);
  Ok(())
}

#[test]
fn partition_independent() -> Result<(), Error> {
  type S = Sketch<1000>;
  let mut whole = S::default();
  let mut part: [S; 7] = Default::default();
  for v in 0_u64..200_000 {
    let hash = ihash::hash64(&v.to_le_bytes());
    whole.insert(hash);
    part[v as usize % 7].insert(hash);
    part[(v as usize + 1) % 7].insert(hash);
  }
  assert!(whole.ndv().abs_diff(200_000) < 30_000);
  let mut union = S::default();
  for s in part.iter().rev() {
    union.merge(&S::restore(s.mask(), s.sample())?);
    assert!(union.sample().len() <= 1000);
  }
  assert_eq!(union, whole);
  union.merge(&whole);
  assert_eq!(union, whole);
  Ok(())
}
