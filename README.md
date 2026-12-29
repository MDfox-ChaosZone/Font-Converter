# Font Converter

[English](#english) · [简体中文](#简体中文) · [GPUI Web / 网页版](web/README.md)

<p align="center">
  <img src="assets/screenshots/font-converter-gpui-light-en.png" alt="Native GPUI desktop, English light theme" width="90%">

</p>

## English

Font Converter is a native **Rust + GPUI** desktop application with an independent CLI. Convert **TTF/OTF ↔ WOFF2** locally using Google WOFF2 and Brotli. WOFF2 decoding chooses TTF or OTF from the font header. WOFF1, collections, outline-format conversion, preview and subsetting are outside the supported feature set.

### Desktop

Start by choosing or dropping fonts or folders into the full-width queue. Folders are scanned recursively. Once files are present, **Add** selects fonts and its arrow offers **Add folder**. A shared output format appears beside the queue count. Mixed batches show the conversion direction per row, and duplicate filenames show their source folders.

Click **Save to** in the footer to choose where converted fonts go. A reset arrow appears for a custom destination. The gear opens conversion mode and parallel tasks. The theme and language buttons sit at the right of the footer. Existing outputs are skipped by default. To change that behavior, add files and open **⋯ → If output exists**. The footer shows when overwrite is enabled. During conversion it shows progress and Cancel. Click the failed count after completion to inspect those files, or open the output folder when the results share a destination.

Outputs default to the source directory. A selected output directory preserves relative paths beneath each selected input folder. Individually supplied files use their filename. Duplicate inputs are deduplicated; competing outputs and outputs replacing an input are errors. Existing outputs default to skip; error and overwrite are explicit options. Directory symlinks are not traversed.

Cancel stops new work; native codec calls already running finish before the batch ends. Closing a busy window offers continuing or cancelling and exiting after completion. Output is written to a same-directory temporary file and committed only after successful conversion. Limits: 256 MiB input and 128 MiB decompressed WOFF2 output. Encoding uses Brotli quality 11 with font transforms.

English/Chinese, light/dark/system theme, parallelism, conversion mode and existing-output policy persist in versioned `settings.json` in the OS configuration directory (`ProjectDirs`: qualifier `io.github`, organization `mdfox-chaoszone`, application `fontconverter`). Defaults follow system theme and select Chinese for a Chinese system locale, otherwise English. Invalid settings restore defaults with a notice. Queues are session-only.

Shortcuts: Ctrl+O adds files, Ctrl+Shift+O adds folders, Ctrl+Enter starts, Escape cancels, Up/Down/Home/End move the selection, Ctrl+R shows the selected file in its folder, Delete removes it, Tab/Shift+Tab move focus.

### CLI v2

```sh
font-converter-cli ./fonts
font-converter-cli --mode encode -o ./converted --existing skip ./fonts
font-converter-cli --mode decode --jobs 2 ./web-fonts
font-converter-cli --dry-run --json ./fonts
```

Options: `--mode auto|encode|decode`, `-o/--output-dir`, `--existing skip|error|overwrite`, `-j/--jobs 1..32`, `--dry-run`, `--json`, and input paths. Default jobs: min(logical CPU count, 4). Dry-run creates no output files or directories. Ctrl+C safely cancels.

JSON stdout contains one final report with `formatVersion: 2`, `options`, `items`, `warnings`, `summary`, `interrupted`, and `dryRun`. Items contain `id`, `input`, `output`, `inputFormat`, `outputFormat`, `status`, `inputBytes`, `outputBytes`, `errorCode`, and `message`. Enums use snake_case; unavailable optional results are null. Exit codes: **0** success (including skipped outputs), **1** scan/conversion failure, **2** invalid arguments or no convertible input, **130** interrupted.

### Build and test

Requirements: Rust 1.100 or newer, Git submodules and a C/C++ compiler. Windows: MSVC and Windows SDK. macOS: Xcode command-line tools, macOS 15+. Linux: Ubuntu 24.04 libraries below, X11/Wayland graphical session and a working Vulkan driver.

```sh
git submodule update --init
cargo run --locked -p font-converter
cargo build --locked --release -p font-converter-cli
cargo test --locked --workspace
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
```

```sh
sudo apt install clang pkg-config libfontconfig-dev libwayland-dev libxkbcommon-x11-dev libx11-xcb-dev libvulkan-dev
```

Pinned OFL fonts and licenses are committed in `tests/fixtures`; missing fonts fail tests. Real round trips are checked with `ttf-parser`: glyph metrics, bounds, character mapping and the name table. WOFF2 normalization means output need not be byte-identical to the original font.

### Packaging

Run on the target OS with Python 3.11+ (packaging only; not an application dependency):

```sh
python packaging/package.py --target x86_64-pc-windows-msvc
# Already built locally without --target:
python packaging/package.py --target x86_64-pc-windows-msvc --skip-build --binaries-dir target/release
```

Output: `dist/<target>`, with checksums and build metadata. Windows x64/ARM64: portable EXE/ZIP. Linux x64/ARM64: AppImage, DEB, RPM (Ubuntu 24.04 baseline; system libraries and GPU drivers required). macOS Apple Silicon: APP ZIP/DMG. Each target has a separate CLI archive. Linux packaging needs `dpkg-deb`, `rpmbuild` and `APPIMAGETOOL` pointing to appimagetool 1.9.1. macOS uses `ditto`, `codesign` and `hdiutil`; optional `APPLE_SIGNING_IDENTITY` and `APPLE_NOTARY_PROFILE` enable Developer ID signing and notarization. Without credentials macOS uses an ad hoc signature and is not notarized. Windows packages are unsigned unless signed separately.

CI covers all five targets. Tag-triggered automation builds a draft release after successful builds. Windows x64 has local verification. Ubuntu x64 and macOS Apple Silicon have package, native file-drop, batch conversion and cancellation checks on hosted runners. See [VALIDATION.md](VALIDATION.md).

### Architecture and licenses

- `engine`: font detection, scan/planning, native codec, atomic writes, cancellable workers.
- `desktop`: GPUI window with self-drawn controls (no component library), virtualized queue, native dialogs, settings and localization.
- `cli`: Clap and JSON v2, sharing the engine without GPUI dependencies.
- `vendor`: pinned Google WOFF2 and Brotli submodules.
- `packaging`: independent native packaging.

Application: [MIT](LICENSE). Third-party notices: [THIRD_PARTY_LICENSES](THIRD_PARTY_LICENSES); additional full licenses in `licenses/`. The desktop depends directly on the published GPUI snapshot (`gpui-pre` / `gpui-pre-platform` 0.3.13, pinned).

## 简体中文

Font Converter 是基于 **Rust + GPUI** 的原生桌面应用，另提供独立 CLI。使用 Google WOFF2 与 Brotli 在本地完成 **TTF/OTF ↔ WOFF2** 双向转换；解码时根据字体头自动选择 TTF 或 OTF。

### 使用

![浅色主题下的全宽字体队列](assets/screenshots/font-converter-gpui-light-zh.png)

队列默认占满窗口。可选择或拖入字体、文件夹，也可在启动时传入路径。文件夹会递归扫描。添加后，点「添加」选择字体，点旁边的箭头添加文件夹。同一批输出格式相同时，目标格式显示在队列标题旁；混合格式逐行显示转换方向，同名文件额外显示来源目录。

点底栏「保存到」可直接更改转换结果的目录。选择自定义目录后，旁边的还原箭头可恢复为源文件所在目录。齿轮按钮展开转换方向和并行任务，底栏右侧的外观和语言图标可直接切换。已有输出默认跳过；添加文件后，可在队列「⋯ → 已有输出文件时」中选择跳过、报错或覆盖。启用覆盖时，底栏会显示「覆盖同名文件」。转换时底部显示进度与取消按钮，完成后可点失败数筛选文件；输出有共同目录时可直接打开。

[查看深色界面与取消结果](assets/screenshots/font-converter-gpui-dark-zh.png)

默认输出到源文件旁；指定目录时保留各输入文件夹的相对路径，单独添加的文件使用文件名。重复输入去重，输出冲突或覆盖输入均报错，不自动改名。已有输出默认跳过，可明确选择报错或覆盖。不递归进入目录符号链接。

取消停止派发后续任务，正在运行的原生编解码完成后收尾。运行时关闭窗口可选择继续运行或取消后退出。输出使用同目录临时文件，成功后才提交，失败不会留下半成品。输入上限 256 MiB，WOFF2 解码输出上限 128 MiB；编码使用 Brotli quality 11 和字体变换。

支持中英切换、系统/浅色/深色主题。语言、主题、并行数、转换方向和已有输出策略保存到系统配置目录内的版本化 JSON；首次按系统语言选择中英并跟随系统主题。配置损坏时提示并恢复默认值；不保存任务历史。快捷键：Ctrl+O 添加文件，Ctrl+Shift+O 添加文件夹，Ctrl+Enter 开始，Escape 取消，上/下/Home/End 移动选中项，Ctrl+R 打开选中文件所在位置，Delete 将其移出队列，Tab/Shift+Tab 切换焦点。

不支持 WOFF1、字体集合、预览、子集化或 TTF 与 OTF 相互转换。

### CLI、构建和交付

参数及命令见上方对应章节。默认并行数为逻辑线程数与 4 的较小值，可选择 1–32。`--dry-run` 只扫描和规划，不创建输出文件或目录；Ctrl+C 安全取消。

JSON 报告为 `formatVersion: 2`，包含选项、任务、警告、统计、中断和 dry-run 标识。退出码：0 成功（含跳过），1 扫描/转换失败，2 参数错误或无可转换输入，130 用户中断。

需要 Rust 1.100 或更高版本、Git 子模块和 C/C++ 工具链。Windows 使用 MSVC 和 Windows SDK；macOS 需要 15+ 和 Xcode 命令行工具；Linux 使用 Ubuntu 24.04 构建基线，运行需要 X11/Wayland 和 Vulkan 驱动。真实测试字体及 OFL 许可证已随仓库提供，缺失时测试失败。

桌面启动：`cargo run --locked -p font-converter`。CLI 编译：`cargo build --locked --release -p font-converter-cli`。完整测试：`cargo test --locked --workspace`。CLI 单独构建不会引入 GPUI。

打包脚本需要 Python 3.11+，应用运行不依赖 Python。Windows 提供便携 EXE/ZIP；Linux x64/ARM64 提供 AppImage、DEB、RPM；macOS Apple Silicon 提供 APP/DMG，各平台独立提供 CLI 归档、校验值和构建元数据。Linux 仍需系统库和 GPU 驱动；macOS 未配置签名/公证时仅使用临时签名，Windows 默认未签名。

已配置五个平台的 CI 和标签触发的草稿发布流程。Windows x64 已在本地验证，Ubuntu x64 和 macOS Apple Silicon 已在托管运行器上验证打包、系统拖放、批量转换和取消。实际结果见 [VALIDATION.md](VALIDATION.md)。源码使用 [MIT](LICENSE)，第三方声明见 [THIRD_PARTY_LICENSES](THIRD_PARTY_LICENSES)。

## 支持与赞助

如果这个项目对你有帮助，欢迎给这个项目点心。任何赞助都不胜感激哦。

### 微信支付与支付宝

| 微信支付 | 支付宝 |
| :---: | :---: |
| ![微信支付收款码](assets/donate/wechat-pay.png) | ![支付宝收款码](assets/donate/alipay.jpg) |
### USDT

- Plasma：`0x742fa2ac27c5d3ff0c337b93ad688d39a77da4c8`
- Aptos：`0xb3ba1611884cc1c2d2d970d081f6c24089d363817a772bddab52a0a278c6ffef`

| Plasma | Aptos |
| :---: | :---: |
| ![Plasma 网络 USDT 充值二维码](assets/donate/usdt-plasma.jpg) | ![Aptos 网络 USDT 充值二维码](assets/donate/usdt-aptos.jpg) |

转账 USDT 时，请同时核对网络和钱包地址。
