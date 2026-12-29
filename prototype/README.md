# Font Converter 3.0 · CPUI 桌面版与网页版

桌面版和[网页版](web/README.md)使用 CPUI 0.4.3，共用 Rust 入口、主题、布局、插画和字形绘制代码。桌面版通过 `../engine` 读写本地文件。网页版编译为 WebAssembly，由浏览器提供文件选择、后台编解码和下载。

下面是桌面版的使用与构建说明。

## 试用

- Windows x64 解压后双击 font-converter-3.exe，无需安装。此测试版未签名。
- 点击「选择字体」或「选择文件夹」，也可以直接拖入文件或目录。右上角依次为明暗切换、转换设置和关于。设置里可以调整并行任务数和重名时自动编号。
- 点击队列中的字体，用 Aa、字形、123 切换预览。字形优先显示「永」，缺少该字时显示 Ag。预览展示字体轮廓，不模拟排版、连字和可变轴调整。
- 添加自己的 TTF、OTF 或 WOFF2，可一次添加文件或递归导入目录。按文件头自动选择方向。TTF 和 OTF 压缩为 WOFF2，WOFF2 根据轮廓类型还原。默认写入源目录，点击保存位置可换目录。跳过已有输出，冲突可移出一项或开启自动编号，不覆盖已有文件。
- 点击「取消转换」可停止后续任务，正在执行的任务会完成。「重试未完成项」会保留成功结果。
- 预览只处理不超过 64 MiB 的源文件，缓存至多 64 项。转换沿用引擎的 256 MiB 源文件、128 MiB WOFF2 解码上限。部分字体可能缺少可显示的字形。界面仅简体中文，设置仅当前会话有效。未提供 WOFF1、TTC/OTC 或 TTF 与 OTF 之间的转换。

## 开发

在包含已初始化 vendor/woff2、vendor/brotli 和 tests/fixtures 的完整仓库中进入 prototype 目录。沿用根项目的 Rust 和 C/C++ 工具链，使用独立 Cargo.lock。

```sh
cargo run --locked --release
cargo test --locked --release
cargo test --locked --release -- --ignored screenshots
```

screens/ 中的画面由 CPUI Offscreen 和实际转换生成。当前交付仅验证 Windows x64，尚未构建和验收 macOS、Linux。

## 资源

- 桌面版和网页版共用 `web/logo.png` 和 `web/cover.png`。生成插画的 Rust 代码位于 `src/art.rs`，仅在测试构建中启用。更新后运行 `cargo test --locked --release -- --ignored web_artwork`，再构建两个版本。
- 插画生成及测试使用的 Fraunces、Manrope、Lobster、Abel 和 Source Code Pro 字体与各自的许可保留在源码目录中。发布包不包含这些字体文件。
- CPUI 及其他依赖许可见压缩包内的 licenses/。
