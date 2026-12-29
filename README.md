# Font Converter 3.0

[English](#english) · [简体中文](#简体中文) · [CPUI Web](web/README.md)

![Font Converter 3.0 desktop queue and preview](assets/queue.png)

## English

Convert **TTF/OTF ↔ WOFF2** locally with Google WOFF2 and Brotli. The desktop and browser apps share a Rust + CPUI interface in Simplified Chinese. Both use the font header to select the conversion direction. The command line runs independently.

### Desktop and web

Drag in fonts or folders, select a row to preview the font, then start conversion. The desktop app writes beside the originals by default. Choose another folder to preserve paths relative to each imported directory. Existing files are skipped by default. Enable automatic numbering to keep conflicting outputs.

The [web app](web/README.md) keeps imported fonts in the browser. Download individual results or a ZIP before closing the tab. The standalone HTML file works offline. [Custom samples and variable axes](assets/web-preview.png) affect the browser preview only.

Single inputs are limited to 256 MiB, decoded WOFF2 to 128 MiB and previews to 64 MiB. WOFF1, collections, subsetting and direct TTF ↔ OTF conversion are unsupported.

### CLI

```sh
font-converter-cli ./fonts
font-converter-cli --mode encode -o ./converted --existing skip ./fonts
font-converter-cli --mode decode --jobs 2 ./web-fonts
font-converter-cli --dry-run --json ./fonts
```

Options: `--mode auto|encode|decode`, `-o/--output-dir`, `--existing skip|error|overwrite`, `-j/--jobs 1..32`, `--dry-run`, `--json`, and input paths. Default jobs: min(logical CPU count, 4). Dry-run creates no output files or directories. Ctrl+C safely cancels.

JSON stdout contains one final report with `formatVersion: 2`, `options`, `items`, `warnings`, `summary`, `interrupted`, and `dryRun`. Items contain `id`, `input`, `output`, `inputFormat`, `outputFormat`, `status`, `inputBytes`, `outputBytes`, `errorCode`, and `message`. Enums use snake_case; unavailable optional results are null. Exit codes: **0** success (including skipped outputs), **1** scan/conversion failure, **2** invalid arguments or no convertible input, **130** interrupted.

### Build and test

Use stable Rust 1.100+, Git and a C/C++ toolchain. On Windows install MSVC and the Windows SDK. On macOS install Xcode command line tools. For Ubuntu, see the [CI build libraries](.github/workflows/ci.yml).

```sh
git submodule update --init
cargo run --locked -p font-converter
cargo build --locked --release -p font-converter-cli
cargo test --locked --workspace
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
```

### Packaging

Run on the target OS with Python 3.11+ (packaging only; not an application dependency):

```sh
python packaging/package.py --target x86_64-pc-windows-msvc
# Already built locally without --target:
python packaging/package.py --target x86_64-pc-windows-msvc --skip-build --binaries-dir target/release
```

On macOS, run `python3 -m pip install -r packaging/requirements-macos.txt` in your build environment before packaging. To check a built image run `bash qa/verify-dmg.sh dist/aarch64-apple-darwin/*.dmg`.

- **DMG:** open the image, drag Font Converter to Applications along the arrow, then eject the image.
- **App ZIP:** unzip and open Font Converter.app directly from a writable folder. No installer is required. Both formats are subject to macOS security checks.

Native artifacts, checksums and build metadata go to `dist/<target>/`. Linux packaging needs dpkg-deb, rpmbuild and the APPIMAGETOOL environment variable. macOS signing and notarization use APPLE_SIGNING_IDENTITY and APPLE_NOTARY_PROFILE. Windows packages are unsigned unless signed separately.

The Windows x64 build and the web client in Chromium and Firefox have been tested locally. Linux, macOS and ARM builds still need verification for 3.0.

## 简体中文

桌面版和[网页版](web/README.md)共用 `app/src` 中的 CPUI 界面。选择或拖入字体、文件夹，点击队列中的字体可切换样张、字形和数字预览。程序自动识别 **TTF/OTF ↔ WOFF2** 的转换方向，字体在本机处理。

- 桌面版默认保存在源文件旁，也可指定目录。已有输出默认跳过，需要保留重名结果时可开启自动编号。取消后，已开始的本地转换会执行完毕，重试会保留成功项。
- 网页版可以调整预览文字和可变字体轴。可单独下载或打包下载，关闭页面前请保存结果。离线版直接打开 `dist/Font-Converter-3.0-offline.html`。
- 单个输入上限为 256 MiB，WOFF2 解压上限为 128 MiB，预览上限为 64 MiB。暂不支持 WOFF1、字体集合、字体子集化和 TTF 与 OTF 互转。
- 命令行使用独立的 `font-converter-cli`，保留第 2 版 JSON 报告格式。参数和示例见 [CLI](#cli)。

### 开发与测试

从仓库根目录执行上面的[构建命令](#build-and-test)。`engine/` 负责桌面和命令行的扫描、转换和写入，`web/` 负责浏览器适配、打包和测试。编解码器的 C++ 接口在 `engine/native/`，上游代码由 `vendor/` 子模块固定版本。

修改插画后，运行 `cargo test --locked --release -p font-converter -- --ignored web_artwork` 和 `cargo test --locked --release -p font-converter -- --ignored icon` 更新共享图片与图标。运行 `cargo test --locked --release -p font-converter -- --ignored screenshots` 生成桌面测试截图。网页构建和测试见[网页版说明](web/README.md)。

[MIT](LICENSE) · [第三方许可](THIRD_PARTY_LICENSES) · [Rust 依赖许可](licenses/Cargo-dependencies.txt)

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
