# How Qut turns an edit into a film

An agent makes the editorial decisions. Qut compiles those decisions into a frame plan and executes it locally. The same project can run from a terminal, a [Cursor or Codex skill](../skills/qut/SKILL.md), or another application that can write a file and read JSON.

```mermaid
flowchart LR
    A["Agent + footage"] --> B["JSON edit"]
    B --> C["Rust frame plan"]
    C --> D["AVFoundation · macOS"]
    C --> E["Media Foundation · Windows"]
    C --> F["WebCodecs · Linux or explicit Web"]
    D --> G["Draft or final MP4"]
    E --> G
    F --> G
    G --> H["Studio review"]
    H -->|Revision by shot ID| B
```

## A revision in twelve frames

The original [Alibi timeline](../demo/alibi.json) runs for 210 frames at 30 fps. The agent can request a longer reach by changing a single field with `qut patch`. The source range remains 24 frames because the clip explicitly sets `take`.

| Event | Original frame | Revised frame | Reason |
| --- | ---: | ---: | --- |
| Reach begins | 42 | 42 | The preceding shot is unchanged |
| Cup starts to fall | 78 | 90 | The reach grows from 36 to 48 frames |
| Crash starts | 106 | 118 | Anchored to the reaction with an offset of −2 |
| Reaction starts | 108 | 120 | The drop lasts 30 frames |
| Closing caption appears | 156 | 168 | Anchored 12 frames into the last shot |
| End, exclusive | 210 | 222 | The film grows by 0.4 seconds |

The [compiler](../src/main.rs) resolves each shot start as the previous end minus the incoming dissolve. A layer starts at its anchor plus its signed offset. Frames are zero-based and ranges exclude their end. Source times use the project frame rate. Explicit `take / frames` sets the playback rate. A freeze holds one source position and mutes the clip.

## Where the work happens

| Stage | Responsibility |
| --- | --- |
| Inspect | `probe` reads track metadata. `sheet` samples nine frames. Both require a media backend. |
| Rough cut | The backend measures audio power in 20 ms windows. [Rust](../src/roughcut.rs) keeps handles around sounds, preserves short pauses and rounds into the quiet span. |
| Compile | Validate IDs, source paths, dimensions, transitions, speed and layer bounds. `compile` only needs the project and local files. |
| Check | `plan` inspects tracks and duration. `doctor project` also attempts a full-size export of up to one second. Later footage can still fail. |
| Render | The engine produces a temporary MP4. Qut links the completed output to a new destination so an existing file stays intact. |
| Review | [Studio](../src/studio.rs) serves a read-only loopback page. The [viewer](../src/review.html) uses the media clock. The standalone `review` page loads local MP4s with source paths removed from the embedded plan. |

## Platform engines

**macOS.** The [native bridge](../src/media.m) constructs AVFoundation tracks, transform ramps and audio mixes. Core Text and Core Graphics rasterize text and graphics. Core Animation composites overlays during export. The system provides the codecs.

**Windows.** The [native backend](../src/mf.rs) is selected by default as `mf`. The [Source Reader](https://learn.microsoft.com/en-us/windows/win32/medfound/source-reader) supplies decoded frames and PCM. Qut uses the presentation timestamps to choose frames, composites the picture with GDI+, and mixes mono or stereo PCM on a 48 kHz clock. It converts BGRA to BT.709 NV12 and passes video and audio samples to the [Sink Writer](https://learn.microsoft.com/en-us/windows/win32/medfound/sink-writer) for MP4 export. The native renderer requires Windows media components. Encoder support depends on the machine. The current build uses CPU compositing. There is no requirement for a browser to encode through this path.

**Linux and optional Web.** The [browser renderer](../web/render.js) runs in a dedicated local Chrome or Edge profile. Mediabunny handles the container. WebCodecs handles video and Canvas draws the layers. A bundled WebAssembly encoder handles AAC. The [offline extension](../web/THIRD_PARTY.md) ships compressed inside the executable. Installation expands a second copy. The Web mixer caps each render with audio at 20 minutes.

The [backend selector](../src/engine.rs) accepts `QUT_BACKEND=apple` on macOS, `QUT_BACKEND=mf` on Windows, and `QUT_BACKEND=web` on all supported platforms. The same frame plan can produce different font rasterization, color conversion and pitch across systems. Check [tested formats and limits](0.3.md) before choosing a delivery format.

## Language and media boundaries

The UI dictionary lives in [locales.json](../src/locales.json). The build compresses it together with the player so Studio and offline review use the same controls. An explicit `?lang=` parameter takes precedence over a remembered choice, then browser preferences and finally English. Language selection changes only the interface. Project names, shot IDs, subtitle text and JSON keys remain untouched. Diagnostic details from the OS can appear in the system language.

Qut works on supplied footage, images, text and audio. The [demo generator](../demo/build-fixtures.sh) creates the example animation and sounds before Qut edits them. Model inference, speech recognition and footage generation are outside the executable.
