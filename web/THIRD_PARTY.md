# Web 扩展来源

- [Mediabunny 1.62.0](https://www.npmjs.com/package/mediabunny/v/1.62.0) 和 [@mediabunny/aac-encoder 1.62.0](https://www.npmjs.com/package/@mediabunny/aac-encoder/v/1.62.0) 来自 Vanilagy 和贡献者。两个包均提供 MPL 2.0 文本。构建脚本保留该文本和项目链接。具体版本和完整性摘要见 [package-lock.json](package-lock.json)。
- 视频解码与编码依赖浏览器的 [WebCodecs](https://developer.mozilla.org/en-US/docs/Web/API/WebCodecs_API)。Qut 没有额外捆绑 Chrome、Edge 或独立 OpenH264 库。
- 为统一 AAC 起始延迟，Web 后端使用固定的 [AAC-LC 编码扩展](https://mediabunny.dev/guide/extensions/aac-encoder)。它包含编译到 WebAssembly 的 FFmpeg AAC 编码代码。无需安装 FFmpeg 命令行。扩展中的预编译模块随依赖提供。原生 Mac 渲染路径不用这个模块。
- [上游源码与构建说明](https://github.com/Vanilagy/mediabunny/tree/v1.62.0/packages/aac-encoder) 和 [FFmpeg](https://ffmpeg.org/) 可供审查。公开发布二进制前仍需确认该模块对应的 FFmpeg 源码、可复现构建、许可告知及分发要求。这里记录组件来源，尚未完成发行审核。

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
