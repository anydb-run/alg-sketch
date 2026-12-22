# 流式去重计数

`sampled_ndv` 接收均匀分布的 64 位哈希，按容量上限保留样本。适合分片统计访客、索引键或事件种类。

## 用法

两个分片有一部分相同的键。合并后，每个哈希只算一次。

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

## 精度与合并

首次超过容量之前，结果等于不同哈希的数量。哈希碰撞会合并不同的键。超限后逐步提高低位连续零的要求，用保留数量乘以采样率的倒数估计基数。容量很小时样本可能为空，结果也可能为零。不要直接输入递增编号。

分片共用相同的容量、键编码、哈希算法和种子。`merge` 取更严格的采样条件再去重。重复合并同一份样本不会重复计数。

用 `mask()` 和 `sample()` 保存状态，迭代顺序不固定。`Sketch::restore` 拒绝不连续的低位掩码、重复哈希、未满足采样条件的哈希及超出容量的快照。调用方负责记录算法、种子和容量。
