# 纯 Rust WOFF2 编解码库计划

记录日期：2026-11-16。状态：待实现。

## 目标与分工

开发一个可独立使用的 Rust 库，提供单字体 **TTF/OTF ↔ WOFF2** 双向转换。Font Converter 是首个使用方，桌面端、CLI 和 Web 端共用同一套编解码逻辑。

| 层次 | 职责 |
| --- | --- |
| 自研 WOFF2 库 | 解析和生成 WOFF2 文件头、字体表目录和数据块；实现字体表的变换与重建；校验输入和输出大小。 |
| 现成的纯 Rust Brotli 库 | 压缩和解压字节流。首选评估 [rust-brotli](https://github.com/dropbox/rust-brotli)。 |
| Font Converter | 负责文件选择、目录扫描、队列、取消和保存结果，通过字节接口调用库。 |

按 [W3C WOFF2 规范](https://www.w3.org/TR/WOFF2/) 实现，使用规范列出的编码器、解码器测试集检验符合性。以 [google/woff2](https://github.com/google/woff2) 为互操作和性能对照，记录每次对比使用的提交与 Brotli 参数。

## 首版范围

- 提供 `encode()` 和 `decode()` 字节接口。接受单个 TrueType 或 CFF 轮廓的 OpenType 字体，解码时保留相应的 TTF/OTF 类型。字体集合（TTC/OTC）留待后续版本。
- 处理普通字体表、TrueType 的 `glyf`/`loca` 变换与重建，以及带 `hmtx` 变换的 WOFF2 输入。覆盖复合字形，并验证可变字体的轴信息和不同轴值下的字形。
- 对截断数据、无效表目录和超限解压返回明确错误。接入 Font Converter 时沿用现有的 256 MiB 输入上限和 128 MiB WOFF2 解码输出上限。

## 实现与验收

| 里程碑 | 工作 | 验收证据 |
| --- | --- | --- |
| 1. 解码外部字体 | 用 Google 工具分别编码 TTF 和 OTF，再用 Rust 库解码。 | 解码输出能被独立字体解析器打开；字符映射、字形轮廓和字宽与原字体相符。 |
| 2. 编码并交叉验证 | 用 Rust 库编码同一组字体，再用 Google 工具解码。加入一款可再分发的中文字体，两个方向都跑。 | 同一中文字体通过“Rust 编码 → Google 解码”和“Google 编码 → Rust 解码”；记录工具版本、样本版本和结果。 |
| 3. 验证实际使用 | 在 Chromium 和 Firefox 中通过 `@font-face` 加载 Rust 生成的 WOFF2，显示样本中确实包含的字符。补跑适用的 W3C 用例和异常输入用例。 | 确认浏览器实际使用了目标字体；中文、复合字形和可变字体样本按预期显示。 |
| 4. 比较并决定接入 | 在同一机器、同一批样本和可比压缩设置下，比较 Rust 版与 Google 版。单独验证原生和 WebAssembly 构建。 | 记录输出体积、编码耗时、解码耗时和失败样本。依据数据决定何时接入 Font Converter，以及何时作为独立 crate 发布。 |

正确性以跨实现互读和字体语义为准。WOFF2 表变换、字体重建和 Brotli 编码选择都可能改变输出字节；文件哈希适合标识测试样本，无法单独判定转换是否正确。
