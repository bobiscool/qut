# Qut

**A 978 KB headless video editing engine for AI agents. A Rust timeline compiler, a local preview studio, and 4K MP4 export in one macOS binary.**

![Qut compiles a JSON shot into a seven-second short. Four frames from The Alibi appear above the five-shot timeline and its audio waveform.](docs/qut.png)

Qut gives an agent a way to edit video with a few lines of JSON. A shot has a name, a source range, and a place in the cut. Shorten a shot and the captions, sound effects, and overlays anchored to later shots move with them. Preview one shot, compare two cuts in Studio, or render the whole film from the same project.

[Quick start](#quick-start) · [Rough cuts](#cut-long-pauses) · [Timeline format](#edit-by-shot) · [Benchmarks](docs/0.3.md) · [中文指南](README.zh-CN.md)

## Quick start

Build with stable Rust. On macOS, install the Xcode command line tools and SDK. The repository includes the packed Web extension, so a normal build needs no Node.js setup.

```sh
cargo build --release --locked
export PATH="$PWD/target/release:$PATH"
qut doctor
```

| Platform | Media engine | Setup |
| --- | --- | --- |
| macOS on Apple Silicon | AVFoundation, Core Graphics, Core Text, Core Animation | Ready after the build |
| Windows x64, Linux x64 or ARM64 | WebCodecs and Canvas in an existing Chrome or Edge | Run `qut add web` and `qut doctor web` |

On Windows, run `.\target\release\qut.exe` or add the release directory to `PATH`. On Mac, set `QUT_BACKEND=web` to try the browser engine. Check that `avc` and `video_decoder` are true. Set `QUT_BROWSER` to an absolute browser path if detection fails.

The Mac build measures **977,552 bytes** with the offline extension archive inside. Installing the optional extension brings the total to **2,554,821 bytes**. These are disk sizes on [one tested system](docs/0.3.md). They exclude the OS, existing browser, fonts, media, caches, and working memory. Qut runs locally. The calling agent supplies the model.

### Make a first cut

Use a video with sound. Each output path must be new.

```sh
qut probe interview.mp4
qut roughcut interview.mp4 cut.json
qut doctor project cut.json
qut render cut.json final.mp4
qut studio cut.json
```

Use `qut init interview.mp4 cut.json` to keep the full take, including silent footage. Studio starts a read-only server on loopback and opens the browser. Edit the JSON while it runs to see the updated draft. Space toggles playback, left and right step by frame, and up and down jump between shots. Stop the server with Ctrl-C.

## Cut long pauses

```sh
qut roughcut interview.mp4
qut roughcut interview.mp4 tight.json --db -38 --min-ms 500 --pad-ms 120
```

The first call only reports the proposed edit. The second writes a standard Qut project. Both return the original and edited frame counts, the number removed, and a list of kept ranges. Each range maps `start` in the source to `at` in the cut for `frames` frames.

Qut measures RMS level in 20 ms windows. With the defaults above, pauses below −38 dBFS lasting at least half a second qualify for trimming. Qut leaves 120 ms beside each sound and rounds inward into the quiet section. Short pauses stay intact. Listen around the cuts before delivery. Music and background noise can mask pauses, and quiet speech can fall below the threshold.

The source must have video and audio and run at most 20 minutes. An all-quiet source or a result over 200 shots fails without writing a project. Lower the threshold to protect soft speech or raise `--min-ms` to keep longer pauses.

```sh
qut doctor project edit.json --codec hevc
qut render edit.json final-hevc.mp4 --codec hevc
```

`doctor project` 会检查全工程素材范围，再按原尺寸试导出开头最多一秒，随后删除临时成片。只有这个片段通过实际编码检查。Mac 在没有指定后端时会先试 Apple，若失败再尝试本机已启用的 Web 扩展。结果包含 `render_env` 时，AI 应把里面的环境变量应用到后续 `render`、`preview` 和 `studio`。例如 `QUT_BACKEND=web qut render edit.json final-hevc.mp4 --codec hevc`。指定后端的任务不会自动改用另一种编码。字幕、画面颜色和变速音频在两个后端间可能有差异。

## 给 AI 的工程格式

```json
{
  "width": 1280, "height": 720, "fps": 30,
  "clips": [
    {"id":"wide", "src":"source.mp4", "start":0, "frames":90},
    {"id":"look", "src":"source.mp4", "start":110, "take":30, "frames":45,
     "dissolve":6, "from":[1,0.5,0.5], "to":[1.5,0.45,0.35]}
  ],
  "layers": [
    {"id":"line", "on":"look", "offset":5, "text":"在这里等一下", "frames":30,
     "rect":[0.1,0.72,0.8,0.16], "size":42, "fade":4, "background":"171920B0"}
  ]
}
```

- 时间用工程帧，区间左闭右开。示例总长为 90 + 45 − 6 = 129 帧。即使源片帧率不同，`start` 和 `take` 也用工程帧表示时间。素材路径相对于工程。
- `take` 是源片时长，默认等于输出 `frames`。30 帧内容放到 45 帧就是三分之二倍速。支持 0.125 到 8 倍。`freeze:true` 使用一个工程帧时段并静音，不能指定 take。建议源片与工程同帧率。
- `dissolve` 属于后一个镜头，重叠时画面和音频交叉淡化。`gain` 取 0 到 1，0 表示静音。`from` 和 `to` 是缩放倍数、水平焦点、垂直焦点，按覆盖画布计算并限制不露边。`mirror:true` 水平镜像。
- 图层的 `on` 指向主镜头 ID，`offset` 可为负。每层选一种素材，`audio` 引用音频或视频的音轨，`video` 是静音画中画，`image` 保留图像透明度，`text` 可用换行符。文字和图片在所有视频上方。叠加音频请预留混音余量。
- 视觉层的 `rect` 和可选 `end_rect` 均为左上角归一化的 [x, y, 宽, 高]。位移动画在两端之间插值，`fade` 是入场和出场各自的帧数。文字使用系统字体，颜色填 RRGGBB 或 RRGGBBAA。字太大时按框缩小，换行由作者决定。
- 用 `qut patch edit.json change.json v2.json` 无损试改。例如 `{"look":{"frames":60}}`。输出和原工程放同一目录，ID 保持稳定，整批校验失败就不生成新版本。增删、重排和分割镜头时直接写新的项目 JSON。旧文件即撤回点。
- `qut studio edit.json v2.json` 可看两个版本。需要热更新时编辑已打开的 JSON。单独预览某一镜用 `qut preview v2.json look clip.mp4`，自动带上左右各半秒上下文，片头片尾按实际范围截断。

## 样片和验证

[三版猫咪短片](demo/) 共享一条原创动画素材。只有生成示例输入的脚本使用 Cairo、pkg-config、C 编译器、FFmpeg 和 Python 3，剪辑与成片均由 Qut 直接完成。

```sh
demo/build-fixtures.sh
qut studio demo/01-装睡.json demo/02-慢镜回放.json
```

竖版示例[《谁碰了我的杯子？》](demo/03-谁碰了我的杯子.json) 可在 Studio 中逐帧查看。

在另一终端可试 `qut patch demo/01-装睡.json demo/faster.patch.json demo/03.json`，把对视缩短半秒。用 `qut review out demo/01-装睡.json demo/03.json` 比较结果。

[0.2 验收记录](docs/portable.md) 包括体积、测试边界与复现方法。[0.1 历史报告](docs/verification.md) 和[功能取舍](docs/scope.md) 记录早期范围。发行件还未签发 Developer ID 公证或 Windows 发行签名。公开分发前还要核对[第三方组件](web/THIRD_PARTY.md)。
