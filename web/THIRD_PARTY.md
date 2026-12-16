# Web 扩展来源

- [Mediabunny 1.62.0](https://www.npmjs.com/package/mediabunny/v/1.62.0) 和 [@mediabunny/aac-encoder 1.65.0](https://www.npmjs.com/package/@mediabunny/aac-encoder/v/1.65.0) 来自 Vanilagy 和贡献者。两个包均提供 MPL 2.0 文本。构建脚本保留该文本和项目链接。具体版本和完整性摘要见 [package-lock.json](package-lock.json)。
- 视频解码与编码依赖浏览器的 [WebCodecs](https://developer.mozilla.org/en-US/docs/Web/API/WebCodecs_API)。Qut 没有额外捆绑 Chrome、Edge 或独立 OpenH264 库。
- 为统一 AAC 起始延迟，Web 后端使用固定的 [AAC-LC 编码扩展](https://mediabunny.dev/guide/extensions/aac-encoder)。它包含编译到 WebAssembly 的 FFmpeg AAC 编码代码。无需安装 FFmpeg 命令行。扩展中的预编译模块随依赖提供。原生 Mac 渲染路径不用这个模块。
- [编码器构建记录](https://github.com/Vanilagy/mediabunny/blob/v1.65.0/packages/aac-encoder/README.md#provenance) 指定了 [FFmpeg 的源码版本](https://github.com/FFmpeg/FFmpeg/tree/60a2818f76dcd1fee3155b1791304af104a0fc1b) 和 Emscripten 4.0.21。AAC WebAssembly 的 SHA-256 为 `4123d56ed650255a14535d8438680a78df67ae9324e4874a88becfb37bf18c66`。FFmpeg 组件采用 LGPL-2.1-or-later。[发布页](https://github.com/bobiscool/qut/releases/tag/v0.3.0) 同时提供完整源码包、许可文本和[重建方法](../docs/distribution.md)。

## 修改和检查扩展

在仓库根目录运行以下命令。只有修改 JS 扩展才需要 Node.js 开发环境。普通 Cargo 构建直接使用已提交的 render.deflate。

```sh
npm ci --prefix web
node web/build.mjs
uv run web/compact.py  # 可选的发行版无损重压缩，验证展开内容不变
git diff --stat -- web/render.deflate
cargo build --release --locked
```

使用已安装的旧版程序执行 `qut remove web`，再用新程序执行 `qut add web`。开发时也可把 `QUT_HOME` 指向独立目录。安装和运行均验证完整字节，未识别的旧文件不会被自动替换或删除。
