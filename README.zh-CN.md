# Qut

[English](README.md) · [0.3 验收记录](docs/0.3.md)

Qut 是给 AI 调用的本地剪辑器。AI 写 JSON，Rust 计算镜头、转场和音轨在时间线上的帧位。人可以在 Studio 里看轨道、逐帧审片、比较改动。所有操作都在本机完成，推理由调用它的 AI 负责。

## 0.3 开发版

对口播或访谈素材，先用 `qut roughcut input.mp4` 只读分析，再用 `qut roughcut input.mp4 edit.json` 写新工程。默认每 20 毫秒测一次音频均方根电平，收紧低于 −38 dBFS 且至少持续 500 毫秒的停顿，声音两端各留 120 毫秒。用 `--db -38 --min-ms 500 --pad-ms 120` 调整。适用于带音轨、时长不超过 20 分钟的视频，最多 200 段。它只按音量判断，音乐和底噪也会影响结果。检查 `clips` 里的源起点 `start`、剪辑后起点 `at` 和长度 `frames`，再审听切点。


