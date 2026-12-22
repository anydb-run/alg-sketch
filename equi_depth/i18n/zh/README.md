# 等深直方图

`equi_depth` 将数值样本压缩成有序的桶，用于估计单点密度、区间占比和合并分片统计。每个桶记录上界与计数，直方图单独保存最小值。

## 合并分片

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

## 选用接口

- `build` 接收未排序样本，去掉非有限值后就地排序。`from_sorted` 借用已升序排列的有限样本。相同上界会合并，实际桶数可能少于上限。
- `merge` 用两个游标按上界依次前进。桶内按均匀分布估算累计计数，再计算相邻差值。合并耗时随输入桶数线性增长，只分配结果空间。总数保持不变，重新分桶会损失精度，合并顺序可能影响分布。
- `selectivity_eq` 二分定位数值所在的桶。单点桶只匹配该点，超出范围时沿用边缘桶的密度。`selectivity_range` 估计闭区间覆盖比例，缺失的一端表示无界。
- 用 `lower()` 和 `bucket_li()` 读取最小值与桶。空直方图用 `Histogram::default()` 创建。恢复非空直方图时，`restore` 校验上界递增、计数为正且总量不溢出。
