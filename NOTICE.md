# Qut

Copyright © 2026 Qut contributors

Qut's original source code is free software. You may redistribute and modify it under the GNU General Public License, version 3 only (`GPL-3.0-only`), as published by the Free Software Foundation. Qut comes without any warranty, including the implied warranties of merchantability or fitness for a particular purpose. See [LICENSE](LICENSE) for the complete terms.

## Third-party software

Third-party code keeps its own copyright notices and license terms. [Cargo.lock](Cargo.lock) and [web/package-lock.json](web/package-lock.json) identify dependency versions. The Rust dependency notices alongside the executable are copied from the locked packages.

The executable embeds [Mediabunny 1.62.0](https://github.com/Vanilagy/mediabunny/tree/v1.62.0) and [@mediabunny/aac-encoder 1.65.0](https://github.com/Vanilagy/mediabunny/tree/v1.65.0/packages/aac-encoder), copyright Vanilagy and contributors. The JavaScript libraries retain the [Mozilla Public License 2.0](https://www.mozilla.org/MPL/2.0/). The extracted renderer includes the MPL text and source links.

The AAC module includes unmodified FFmpeg libavcodec and libavutil, copyright the FFmpeg contributors, licensed under LGPL-2.1-or-later. See [the exact FFmpeg source](https://github.com/FFmpeg/FFmpeg/tree/60a2818f76dcd1fee3155b1791304af104a0fc1b) and [encoder build record](https://github.com/Vanilagy/mediabunny/blob/v1.65.0/packages/aac-encoder/README.md#provenance). Linux executables use [musl](docs/musl-COPYRIGHT). The Windows release uses the MSVC target. Local MinGW cross-builds are separate development artifacts.

## Source and notices

[Qut v0.3.0](https://github.com/bobiscool/qut/releases/tag/v0.3.0) provides the corresponding source archive, GPL text, dependency notices and SHA-256 checksums alongside the executables. See [distribution instructions](docs/distribution.md) for the dependency sources and how to rebuild with a modified library.
