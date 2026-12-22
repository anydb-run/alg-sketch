# ultra_loglog

支持 `no_std` 与 `alloc` 的 UltraLogLog 基数估计库，实现 Otmar Ertl 在 VLDB 2024 提出的 8 位寄存器编码与闭式 FGRA 估计器。

使用 [fearless_simd](https://crates.io/crates/fearless_simd) 向量化加速寄存器合并，使用 [libm](https://crates.io/crates/libm) 提供无标准库数学计算，使用 [ihash](https://crates.io/crates/ihash) 提供默认字节哈希。

## 性能评测

在 Apple Silicon 发布构建下运行基准评测的实测结果如下。

合并吞吐量（向量化与标量参考实现对比）：

- `p=10`（1024 字节寄存器）：向量化 `91.5 ns`（`11.19 GB/s`），标量 `941.9 ns`，加速 `10.30x`
- `p=12`（4096 字节寄存器）：向量化 `370.9 ns`（`11.04 GB/s`），标量 `4150.9 ns`，加速 `11.19x`
- `p=14`（16384 字节寄存器）：向量化 `1488.4 ns`（`11.01 GB/s`），标量 `26190.1 ns`，加速 `17.60x`

单次与四路展开批量插入吞吐量（100 万次随机 64 位哈希）：

- `p=10`：单次 `1.75 ns/op`（`570.5 M/s`），批量 `1.59 ns/op`（`630.5 M/s`）
- `p=12`：单次 `2.32 ns/op`（`431.2 M/s`），批量 `2.16 ns/op`（`463.4 M/s`）
- `p=14`：单次 `3.79 ns/op`（`263.6 M/s`），批量 `3.44 ns/op`（`290.7 M/s`）

精度评测（基数 `100000`，256 组独立试验）：

- `p=10`（内存 1024 字节）：平均偏差 `-0.034%`，实测相对标准误差 `2.304%`，理论值 `2.444%`，同内存 HyperLogLog 理论值 `3.250%`
- `p=12`（内存 4096 字节）：平均偏差 `-0.162%`，实测相对标准误差 `1.200%`，理论值 `1.222%`，同内存 HyperLogLog 理论值 `1.625%`

## 特性

- 精度参数范围限定为 `4..=20`，超出范围或精度不匹配时显式返回错误
- 单字节寄存器按 `(k << 2) | h` 编码，`0` 表示空槽位，高 6 位记录主秩，低 2 位记录次级历史位
- 插入与合并共用同一套寄存器转移规则，满足交换律、结合律与幂等律
- 合并内核采用无分支向量指令实现，与标量参考实现逐字节等价
- 内置带魔数、版本、保留字段与寄存器合法性校验的序列化格式，支持零拷贝借用视图直接估算
- 纯安全 Rust 实现，零 `unsafe`

## 使用演示

```rust
use ultra_loglog::{UltraLogLog, UltraLogLogRef};

fn main() {
  let mut left = UltraLogLog::new(12).expect("valid precision");
  let mut right = UltraLogLog::new(12).expect("valid precision");

  // 向两个独立草图写入有交集的键集合。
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

  // 使用向量化寄存器合并。
  left.merge(&right).expect("matching precision");
  let est_merged = left.estimate();

  // 序列化并通过零拷贝借用视图校验与读取。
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

## 接口说明

- `MIN_PRECISION`、`MAX_PRECISION`、`HEADER_LEN`：精度边界与序列化头部长度常量
- `UltraLogLog`：可变基数估计草图，提供 `new`、`add_hash`、`add_key`、`add_hash_batch`、`merge`、`estimate`、`precision`、`len`、`is_empty`、`clear`、`as_bytes`、`to_bytes`、`from_bytes`、`as_ref`
- `UltraLogLogRef`：基于序列化字节的零拷贝只读视图，提供 `from_bytes`、`precision`、`estimate`、`as_bytes`、`is_empty`
- `merge_bytes`：基于向量指令的原地寄存器字节合并函数
- `merge_bytes_scalar`、`merge_reg_scalar`：标量参考合并函数，用于等价校验与对比评测
- `Error`：参数校验、合并与反序列化失败时返回的错误枚举，实现 `Display` 与 `core::error::Error`
