# Qut 0.2 开发版验收

2026-12-16，在 Apple M1 Max、macOS 26.5.1 上测试。打包按单个平台和单一安装目录计量，单位为字节。

| 目标 | 程序 | 程序加展开的 Web 扩展 | ZIP | 验证范围 |
|---|---:|---:|---:|---|
| macOS ARM64 | 992,800 | 2,569,341 | 702,577 | Apple、Chrome 完整回归，Edge 小样和预览热更新 |
| Windows x64 | 969,216 | 2,545,757 | 685,792 | 交叉构建及打包。Windows CI 另行源码构建并通过 Web 剪辑测试 |
| Linux ARM64 | 1,072,016 | 2,648,557 | 769,236 | Linux 6.10.14 虚拟机内离线安装、编译、缺少浏览器、移除与预算边界，未导出 |
| Linux x64 | 1,168,336 | 2,744,877 | 786,344 | 交叉构建及打包。Ubuntu CI 另行源码构建并通过 Web 剪辑测试 |

程序已含 403,741 字节的压缩包。安装再加 1,576,541 字节。计入两份数据后仍需严格小于 4,000,000 字节。系统组件、机器原有浏览器和字体、临时配置、预览缓存、成片及开发工具另计。未限制内存。Linux ARM64 用附有不同长度填充的两个临时程序副本测试了边界，3,999,999 字节成功，4,000,000 字节拒绝且没有留下扩展文件。

## 编码实测

[按文件和后端列出的结果](codec-matrix.json)来自同一台 Mac。每组用 30 fps 源片做 18 帧缩放剪辑。测试脚本独立解码检查帧数、宽高、非黑画面、目标编码和有声采样。音频测试先把原视频静音，再把音频文件作为独立轨混入。仅通过读元数据没有计作导出通过。

| 输入或目标 | Mac 原生 | Mac 上的 Chrome |
|---|---|---|
| H.264 + AAC，MP4 | 通过 | 通过 |
| HEVC Main 和 Main 10 + AAC，MP4 | 均通过 | 均通过 |
| ProRes 422 + PCM，MOV | 通过 | 能识别，无法解码 |
| VP9 + Opus，WebM | 无法读取 | 通过 |
| AV1 + AAC，MP4 | 识别和工程检查通过，导出失败 | 通过 |
| H.264 + AAC，MKV | 无法读取 | 通过 |
| WAV PCM、M4A AAC、MP3、FLAC、Ogg Opus | 五组通过 | 五组通过 |
| 3840 × 2160 H.264 源导出 H.264 和 HEVC | 均通过 | 均通过 |
| 640 × 360 H.264 源导出 HEVC | 通过 | 通过 |

合计 Apple 12/15、Chrome 14/15，合并覆盖 15 种样本。每次任务使用一个后端。若同一工程同时包含只有不同后端能解码的源片，仍可能需要先转码。没有验证 HDR 色彩保真、10 位输出、4K 长片或所有容器和编码组合。

`qut doctor project` 在本机对 ProRes 返回 apple，对 AV1、VP9 和 MKV 返回 web 和所需环境变量。该命令只实际试导出开头至多一秒。正式渲染、预览和 Studio 需显式使用诊断返回的 `render_env`。在执行完整项目之前，仍可用 `preview` 单独验证靠后的镜头。

Web 扩展复用浏览器 [WebCodecs](https://developer.mozilla.org/en-US/docs/Web/API/WebCodecs_API) 编解码视频，浏览器构建、操作系统、分辨率及驱动都会影响结果。AAC 使用 [WASM 编码模块](../web/THIRD_PARTY.md)。Web 在内存中混合双声道 48 kHz 音频，混音区间最长 20 分钟，变速会改变音高，输出 MP4 也暂存在内存中。建议短项目先行，按需要切段。

## 复现

- `cargo build --release --locked` 后运行 `python3 tools/portable.py`。脚本使用独立扩展目录及自带的 1 秒蓝底音调小样，验证重复安装、拒绝未识别文件、缺少浏览器、局部与完整输出、Studio 自动刷新及移除。`--offline` 跳过浏览器。[首次远端测试](https://github.com/bobiscool/qut/actions/runs/49697401527) 在 Windows、Ubuntu 和 macOS 上均通过了源码构建和上述 Web 剪辑测试。CI 未直接执行本页所列的交叉构建 ZIP。
- 交叉构建使用 `tools/cross-build.sh`。需要 Rust Linux musl 两种目标和 Windows MSVC x64 目标、rust-lld、lld-link 和已就绪的 xwin SDK。运行 `python3 tools/package.py` 检查预算和 ZIP 内文件。打包校验和随四份 ZIP 写入 dist/0.2。
- Mac 安装 `qut add web` 后执行 `python3 tools/codec-matrix.py`。测试工具使用 FFmpeg 和 ffprobe 制作小样并独立解码验证，Qut 进程的 PATH 只含系统目录。
- `python3 tools/verify.py` 运行合成素材回归。附加旧工程 samples 路径会增加两条 59.5 秒 1080p60 横竖屏样本。加 `QUT_BACKEND=web` 重跑浏览器后端。旧工程的素材和绝对路径不随仓库分发。

## 完整回归结果

最终构建在 [Apple 原生](0.2-apple.json) 和 [Chrome Web](0.2-web.json) 各通过 142 项断言。每条 59.5 秒长样片均输出并解码了 3,570 帧。音频独立解码后 Apple 为 59.50 秒，Web 为 59.52 秒。Web 的 AAC 包尾部会有少量补齐。定位测试的声音落在第 50 至第 149 个 10 毫秒窗口。两种后端都通过了 100 段切点、叠化、快慢速、定格、镜像、画中画、图片与文字时窗、局部预览和防覆盖测试。

两套测试串行执行。横屏与竖屏各一次导出时长在 Apple 为 34.10 秒和 26.64 秒，在 Chrome 为 12.37 秒和 12.38 秒。编码预设、输出文件大小及后台负载不同，这些数字只能反映各自这一次导出的用时。
