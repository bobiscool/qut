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

Open `review-alibi/index.html` to compare both full-resolution exports offline. The patch adds 12 frames to the reach. The crash and the final caption follow their shots automatically. The source and the original timeline stay intact.

## Agent interface

Run `qut` for the command list and `qut help` for the schema. Commands write JSON to stdout. A failed command returns `{"ok":false,"error":"…"}` and exits nonzero.

| Task | Command |
| --- | --- |
| Inspect tracks and a nine-frame contact sheet | `qut probe FILE` · `qut sheet FILE contact.jpg` |
| Check structure and paths without a renderer | `qut compile EDIT.json` |
| Check media tracks and source ranges | `qut plan EDIT.json` |
| Test the first second at output resolution | `qut doctor project EDIT.json --codec hevc` |
| Review a shot with half a second of context on each side | `qut preview EDIT.json SHOT_ID shot.mp4` |
| Watch multiple drafts update in place | `qut studio A.json B.json --no-open` |
| Export H.264 or HEVC with AAC when audio is present | `qut render EDIT.json final.mp4 --codec h264` |

Codec availability depends on the machine and the source. Apply the `render_env` returned by the project check to subsequent commands. Studio previews cap the long edge at 1280 pixels. Use `render` or `review` for full resolution.

To use Qut from Codex, put the binary on `PATH` and copy [skills/qut](skills/qut/) into `~/.codex/skills/`. Keep its references directory alongside `SKILL.md`. Then try this prompt.

> $qut Tighten long pauses in interview.mp4. Leave a little air around each sentence. Open both versions in Studio so I can compare them.

## Development

[0.3 measurements and reproduction steps](docs/0.3.md) · [Earlier platform tests](docs/portable.md) · [Editing guide](skills/qut/references/editor.md) · [Third-party notices](web/THIRD_PARTY.md)

This is a development build. The Web extension includes a WebAssembly AAC encoder. Public distribution still needs a licensing review and platform signing.
