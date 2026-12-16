# Qut

**AI-native video editing in a single executable.** Qut aims to replace CapCut and Adobe Premiere Pro for AI agents.

![Qut — Cut by intent. The cat and falling cup above ten synchronized tracks at frame 94.](docs/qut.png)

[Open the ten-track edit](demo/alibi-10.json) · [Rebuild the poster](docs/0.3.md#ten-track-poster)

> “Hold the reach a little longer. Let the crash land just before we see the cat’s face.”

In [The Alibi](demo/alibi.json), the agent changes one line, `{"reach":{"frames":48}}`. The paw now takes 12 frames longer to cross the table. The crash moves from frame 106 to 118, still two frames before the reaction. The caption follows the last shot. You can review both cuts before choosing one.

[How it works](#how-it-works) · [Quick start](#quick-start) · [Cursor and Codex](#cursor-and-codex) · [Benchmarks](docs/0.3.md) · [GPLv3](#license) · [中文](README.zh-CN.md)

## How it works

1. **The agent directs.** Cursor, Codex or another caller inspects the footage and writes a JSON project. The model runs outside Qut. Each shot has a stable ID, a source range and a duration.
2. **Rust compiles.** Qut validates paths and ranges, subtracts transition overlaps and resolves anchored layers to absolute frames. `compile` works without a media decoder. `plan` checks the source tracks and durations.
3. **The media engine renders.** The selected backend reads the source, composites frames, mixes audio and encodes MP4 locally. A rough cut uses audio levels to find pauses. It does not transcribe speech.
4. **A human reviews.** Studio renders drafts on file changes. `preview` isolates a shot with context, `patch` writes a new revision, and `render` exports the full timeline. All three use the same frame calculations.

[Follow a shot from JSON to MP4](docs/architecture.md) · [Inspect the CLI contract](src/contract.txt)

## Quick start

Run `qut` on macOS or Linux and `qut.exe` on Windows. The executable can run on its own. Keep the [license](LICENSE), [third-party notices](NOTICE.md) and checksums alongside it when preparing a distribution.

To build from source, use stable Rust. On macOS, install the Xcode command line tools and SDK. The repository includes the packed Web extension, so a normal build needs no Node.js setup.

```sh
cargo build --release --locked
export PATH="$PWD/target/release:$PATH"
qut doctor
```

| Platform | Media engine | Setup |
| --- | --- | --- |
| macOS on Apple Silicon | AVFoundation, Core Graphics, Core Text, Core Animation | Ready after the build |
| Windows x64 | Media Foundation for decoding and export, GDI+ for graphics | Windows media components required. Cross-built, native playback and export pending Windows testing |
| Linux x64 or ARM64 | WebCodecs and Canvas in an existing Chrome or Edge | Run `qut add web` and `qut doctor web` |

On Windows, run `.\target\release\qut.exe` or add the release directory to `PATH`. On Mac or Windows, set `QUT_BACKEND=web` to select the browser engine explicitly. For Web, run `qut add web` once, then `qut doctor web`. Check that `avc` and `video_decoder` are true. Set `QUT_BROWSER` to an absolute browser path if detection fails.

The Windows x64 build measures **1,057,792 bytes**. The Mac build measures **977,600 bytes** with the offline extension archive inside. Installing the optional extension brings the total to **2,554,869 bytes**. These are disk sizes on [one tested system](docs/0.3.md). They exclude the OS, existing browser, fonts, media, caches, and working memory. Qut runs locally. The calling agent supplies the model.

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

Studio and offline review support English, Simplified Chinese, Traditional Chinese, Japanese, Korean, Spanish, French, German and Portuguese. The language picker overrides browser preferences. Unmatched languages fall back to English. Add `?lang=en` to a Studio or review URL to open it in English. The UI language is independent of captions and project names.

## Cut long pauses

```sh
qut roughcut interview.mp4
qut roughcut interview.mp4 tight.json --db -38 --min-ms 500 --pad-ms 120
```

The first call only reports the proposed edit. The second writes a standard Qut project. Both return the original and edited frame counts, the number removed, and a list of kept ranges. Each range maps `start` in the source to `at` in the cut for `frames` frames.

Qut measures RMS level in 20 ms windows. With the defaults above, pauses below −38 dBFS lasting at least half a second qualify for trimming. Qut leaves 120 ms beside each sound and rounds inward into the quiet section. Short pauses stay intact. Listen around the cuts before delivery. Music and background noise can mask pauses, and quiet speech can fall below the threshold.

The source must have video and audio and run at most 20 minutes. An all-quiet source or a result over 200 shots fails without writing a project. Lower the threshold to protect soft speech or raise `--min-ms` to keep longer pauses.

## Edit by shot

The [five-shot edit](demo/alibi.json) follows a cat, a cup, and a questionable alibi. In the second shot, Qut plays 24 source frames over 36 output frames while pushing in on the paw.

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

At frame 94, the cup is falling and all ten tracks are active. The [poster project](demo/alibi-10.json) layers a replay and an animated focus frame over the five shots, adds titles and captions, and mixes a score, street ambience, percussion, foley and sweeps. The [simpler cut](demo/alibi.json) uses the same camera moves and timing.

The fixture generator needs Cairo, pkg-config, a C compiler, Python 3, and FFmpeg. Qut itself uses the platform media engine for editing and export.

```sh
bash demo/build-fixtures.sh
cd demo
qut plan alibi-10.json
qut render alibi-10.json ten-track.mp4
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

## Cursor and Codex

One [Agent Skill](skills/qut/SKILL.md) covers both editors. Put the executable on `PATH` and copy the whole `skills/qut` directory to `~/.agents/skills/qut`. For a project-only installation, copy it to `.agents/skills/qut` inside that project. Preserve `references/` and `agents/`. The skill works in the language of your request.

**Cursor** — Select `/qut` and try “Cut this interview to 30 seconds and show me the two longest pauses before trimming.”

**Codex** — Try “$qut Make a vertical cut of this clip. Keep the subject in frame, preserve the original audio, and open Studio.”

See [Cursor skills](https://cursor.com/docs/context/skills) and [Codex skills](https://developers.openai.com/codex/skills/) for discovery settings.

## Development

[0.3 measurements and reproduction steps](docs/0.3.md) · [Earlier platform tests](docs/portable.md) · [Editing guide](skills/qut/references/editor.md) · [Third-party notices](web/THIRD_PARTY.md)

## License

Copyright © 2026 Qut contributors. Qut's original code is licensed under the [GNU General Public License, version 3 only](LICENSE) (`GPL-3.0-only`). The software comes without warranty.

Third-party components retain their own terms. See [NOTICE.md](NOTICE.md) for dependencies and the outstanding source review for the bundled AAC encoder. These are unsigned development builds.
