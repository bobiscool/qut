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

## Edit by shot

The [cover film](demo/alibi.json) follows a cat, a cup, and a questionable alibi. In the second shot, Qut plays 24 source frames over 36 output frames while pushing in on the paw.

```json
{
  "width": 1280, "height": 720, "fps": 30,
  "clips": [
    {"id": "glance", "src": "take.mp4", "frames": 42},
    {"id": "reach", "src": "take.mp4", "start": 42, "take": 24, "frames": 36,
     "from": [1.34, 0.53, 0.5], "to": [1.6, 0.62, 0.55]}
  ],
  "layers": [
    {"id": "tap", "audio": "plop.wav", "on": "reach", "offset": 25, "frames": 10}
  ]
}
```

All times use integer project frames, including source ranges. Media paths resolve relative to the JSON file. Shots play in sequence. A `dissolve` on the incoming shot overlaps the preceding shot by that many frames. Camera values specify zoom and normalized horizontal and vertical focus.

Each layer anchors to a shot ID via `on` and a signed `offset`. Use `audio` for a separate sound, `video` for a silent inset, `image` for artwork, or `text` for captions. Visual layers use a normalized `rect` and can animate to `end_rect`. See [the CLI contract](src/contract.txt) for more fields.

### Reproduce the cover

The fixture generator needs Cairo, pkg-config, a C compiler, Python 3, and FFmpeg. Qut itself uses the platform media engine for editing and export.

```sh
bash demo/build-fixtures.sh
cd demo
qut compile alibi.json
qut preview alibi.json reach shot.mp4
qut render alibi.json film.mp4
echo '{"reach":{"frames":48}}' > slower.json
qut patch alibi.json slower.json v2.json
qut review review-alibi alibi.json v2.json
```

竖版示例[《谁碰了我的杯子？》](demo/03-谁碰了我的杯子.json) 可在 Studio 中逐帧查看。

在另一终端可试 `qut patch demo/01-装睡.json demo/faster.patch.json demo/03.json`，把对视缩短半秒。用 `qut review out demo/01-装睡.json demo/03.json` 比较结果。

[0.2 验收记录](docs/portable.md) 包括体积、测试边界与复现方法。[0.1 历史报告](docs/verification.md) 和[功能取舍](docs/scope.md) 记录早期范围。发行件还未签发 Developer ID 公证或 Windows 发行签名。公开分发前还要核对[第三方组件](web/THIRD_PARTY.md)。
