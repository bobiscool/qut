# Qut

Copyright © 2026 Qut contributors

Qut's original source code is free software. You may redistribute and modify it under the GNU General Public License, version 3 only (`GPL-3.0-only`), as published by the Free Software Foundation. Qut comes without any warranty, including the implied warranties of merchantability or fitness for a particular purpose. See [LICENSE](LICENSE) for the complete terms.

## Third-party software

Third-party code keeps its own copyright notices and license terms. [Cargo.lock](Cargo.lock) and [web/package-lock.json](web/package-lock.json) identify dependency versions. The Rust dependency notices alongside the executable are copied from the locked packages.

The executable embeds a compressed Web renderer, including [Mediabunny and its AAC encoder 1.62.0](https://github.com/Vanilagy/mediabunny/tree/v1.62.0), copyright Vanilagy and contributors. The JavaScript libraries are distributed under the [Mozilla Public License 2.0](https://www.mozilla.org/MPL/2.0/). The extracted renderer includes the MPL text and source link. The AAC module incorporates [FFmpeg](https://ffmpeg.org/) code compiled to WebAssembly. See the [encoder build instructions](https://github.com/Vanilagy/mediabunny/tree/v1.62.0/packages/aac-encoder).

The Windows GNU cross-build also links MinGW-w64 runtime components, LLVM compiler-rt and libunwind. Include the applicable runtime notices and sources when distributing that build.

## Distribution status

This is a local development build. Before distributing binaries, provide matching [Corresponding Source under GPLv3 section 6](https://www.gnu.org/licenses/gpl-3.0.html#section6), including build scripts, and review the source and notice requirements of the embedded dependencies. The exact FFmpeg revision and build configuration behind the bundled AAC module still need verification. The upstream links alone do not supply all corresponding source.
