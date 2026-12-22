# 有序键直方图

`ord_histogram` 处理可排序的键。一次排序取得每个键的频次、原始位置与键序的相关系数，并支持按不同桶数建立直方图。适合字节串、整数与复合键。

## 用法

相同的键始终在同一个桶中。即使热点跨过目标分桶位置，也能完整保留其频次。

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

## 估计方法

- `Ranked::new` 按键排序，并列键取平均秩。在同一缓冲区压缩频次，按组累加协方差。空样本和常量的相关系数按约定取一。
- `histogram` 根据剩余行数与桶数调整目标，每个桶至少保留一个不同的键。每个桶记录两端的键与频次、累计行数和桶内不同值数。
- `selectivity_eq` 二分定位桶。桶端点的频次精确，桶间空隙返回零。桶内其他键使用去掉两个端点后的平均频次，可能高估不存在的键。
- `selectivity_range` 通过 `Bound` 区分开闭区间，两次二分即可求解。整桶与已知端点按实际行数计算。键只有顺序时无法推断桶内距离，单个未知边界取内部中间秩，两个不同边界同处一个桶内时按均匀位置的期望跨度估算。偏斜或窄区间应增加桶数，或保留精确计数。

## 内存与复杂度

样本排序耗时 O(n log n)，排序后按不同键数线性分桶。直方图只复制边界键，查询耗时 O(log b)，其中 b 是桶数。`into_counts` 移交排序缓冲区。`retain_frequent` 先选择再排序，按频次降序、同频键升序保留前缀。两者均保留原容量，长期持有小结果时可按需缩容。

## 已聚合的频次

已有按键严格递增的正整数频次时，用 `Histogram::from_counts` 直接构造直方图。耗时随不同键数线性增长，不会按权重展开。乱序、重复键、零权重或总数溢出均返回 `None`。

`compact_counts` 原地把相邻键的权重合并到组内最大键，适合限制范围统计的存储量。容量大于一时保留最小和最大键，总权重不变。返回值是本轮合并引入的最大累计行数误差。多次压缩需累计误差上界。压缩后的权重不能用作单键的精确频次。
