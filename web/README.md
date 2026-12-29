# Font Converter 3.0 · CPUI Web

和桌面版共用 `../app/src/main.rs`、`view.rs` 和 `art.rs`。CPUI 直接绘制浏览器 Canvas 上的按钮、队列、样张和对话框。`web_jobs.rs` 管理网页端队列和转换任务。`index.html` 提供画布、加载提示、读屏状态和文件选择器。JavaScript 负责对接浏览器文件、Worker、ZIP 和下载接口。首次转换或预览 WOFF2 时才加载 Google WOFF2 和 Brotli 编解码模块，每个任务有独立的 Worker 和 WebAssembly 内存。

## 试用

- 离线版直接打开仓库根目录下的 `dist/Font-Converter-3.0-offline.html`，无需服务器。界面字体和两个 WebAssembly 模块随页面内嵌，浏览器需支持 DecompressionStream。
- 静态站点包为 `dist/Font-Converter-3.0-web.zip`。解压到 HTTP 静态站点目录，支持部署在子路径。本地预览只需运行下方的 HTTP 服务。
- 点击「选择字体」或拖入文件、文件夹。支持文件夹选择的浏览器也可点击「选择文件夹」。
- 字形样张优先展示「永」，不含该字时展示 Ag。可输入自定义内容。可变字体的轴只影响预览，样张取自导入字体的轮廓。界面使用内嵌的 Noto Sans SC 子集，罕见字可能无法显示，下载文件名仍保留这些字符。
- 冲突按本批次的相对输出路径检查。选择自动编号可保留同名条目。ZIP 保存目录层级，单文件由浏览器负责保存。既有本地文件由浏览器的下载设置管理。
- 转换或下载期间请保持页面打开。离开页面后队列和结果会丢失。页面不上传字体。单个输入不超过 256 MiB，WOFF2 解压输出不超过 128 MiB。预览限制为 64 MiB 输入；ZIP32 不支持 4 GiB 以上的包，批量转换受浏览器可用内存限制。

## 构建

在 `web` 运行以下命令。需要 Rust 稳定版、Python 3、WASI SDK 34 和已初始化的 `vendor/woff2`、`vendor/brotli`。可用环境变量 `WASM_BINDGEN` 指定匹配 Cargo.lock 的 wasm-bindgen 可执行文件。

```sh
rustup target add wasm32-unknown-unknown
cargo install --locked wasm-bindgen-cli --version 0.2.131
python -B build.py --sdk PATH_TO_WASI_SDK
python -B package_web.py
python -B -m http.server 8137 --bind 127.0.0.1 --directory dist
```

首次构建和更新编解码器时需要指定 SDK。之后运行 `python -B package_web.py` 会重新构建界面并生成静态部署包与离线单文件。部署时为 .wasm 设置 application/wasm 类型，建议启用 HTTP 压缩。依赖许可随站点和离线页面一起提供。

## 验证

保持本地服务运行，在本目录的另一个终端执行以下命令。默认访问 http://127.0.0.1:8137/ ，可通过 `FONT_WEB_URL` 更改地址。

```sh
python -m pip install -r requirements-test.txt
python -m playwright install chromium firefox
python -B verify.py
```

测试使用 `../app/assets` 和 `../tests/fixtures` 的字体，覆盖静态站点和离线页面，核对下载结果的字符映射、字形顺序、字宽和可变轴，并检查文件夹结构、冲突处理、取消重试和离线网络请求。截图输出至 `shots/`。测试字体不进入网页发布包。

界面字体已随源码提供。只有更新字符集时才需要安装上面的测试依赖，并用原版 Noto Sans SC 可变字体运行 `python ../packaging/subset_ui.py PATH_TO_NOTO_SANS_SC_TTF`。脚本保留常用中文、标点和界面源码中的字符。
