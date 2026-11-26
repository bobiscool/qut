---
name: qut
description: 用 Qut CLI 实际剪辑本地视频或修改 Qut JSON 时间线，完成裁切、变速、定格、转场、字幕、画中画、配乐、音效、Studio 预览和 MP4 导出。适用于用户提供了素材或工程并希望得到剪辑结果的任务。
---

# Qut

把需求落实成可重编的工程。用户要成片时，实际导出、查验并链接 MP4 和工程文件。只要求预览、方案或修改工程时，按要求控制范围。

## 确认环境与素材

- 用 `qut doctor` 查看版本、后端和体积，读 `qut help` 中当前版本的工程示例。PATH 缺少可执行文件时可查 `~/.local/bin/qut` 或当前 Qut 仓库的 release 构建。Skill 本身不含引擎。
- macOS 默认使用 Apple。Windows 和 Linux 使用 Web。需要 Web 时，若 `data.web.installed` 为假、无文件冲突，且 `with_web_bytes` 小于 `limit_exclusive`，可运行 `qut add web` 离线安装内置扩展。用 `qut doctor web` 检查本机 Chrome 或 Edge，必要时将 `QUT_BROWSER` 指到已有浏览器的可执行文件。
- 用 `qut probe FILE` 读取实际时长、音视频轨道和编码。用 `qut sheet FILE NEW.jpg` 查看九宫格与对应秒数。看图后再确定动作时刻和裁切焦点。若 Mac 原生无法读取源片，尝试在上述检查后用 `QUT_BACKEND=web` 重试。按用户指定的后端和格式执行。

