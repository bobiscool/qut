# Building and publishing Qut

End users can [download one executable](../README.md#download-qut). This page is for maintainers.

## Release process

The [release workflow](../.github/workflows/release.yml) runs on changes to `.github/release.txt` on `main`. The file contains the exact Cargo version. The publish job prefixes it with `v` for the Git tag. A new run replaces an unfinished run. For a new version update the manifests, platform staging directory when the minor version changes, README links and [release notes](release.md) together. Verify the dependency versions and hashes in [the packager](../tools/release.py). Push the marker only when ready to publish. A manual run from `main` can retry a failed build before a release exists.

The four runners test their own binaries, including native rendering on Windows and macOS. Linux packages target musl on x86-64 and AArch64. The 1.5 MB executable budget and 4 MB total budget include the embedded Web package. Unpacked Web code is counted again in the total. Browser and operating system components are excluded.

Only the publish job can write a release. It checks architectures, compares SHA-256 hashes, collects the license notices and prepares a source archive. GitHub CLI uploads the four raw executables, licenses, checksums and corresponding source for the exact commit. CI downloads the assets again and compares their checksums. A release with the same tag is never intentionally overwritten.

## Rebuild from the source bundle

Download `qut-0.3.0-source.tar.gz` from [v0.3.0](https://github.com/bobiscool/qut/releases/tag/v0.3.0). It includes the tracked Qut project, vendored Rust crates, Web build sources and FFmpeg source. GitHub's automatic repository archives contain only tracked files.

With the Rust toolchain and your platform SDK installed, extract the archive and run these commands inside its top-level directory.

```sh
cargo test --offline --locked
cargo build --release --offline --locked
```

The Rust build uses `web/render.deflate`. To modify that payload, follow [the Web build steps](../web/THIRD_PARTY.md). The `upstream` directory holds the sources and build scripts for Mediabunny and its AAC extension at their pinned revisions, including `packages/aac-encoder/src/bridge.c`. It also contains the FFmpeg archive. Extract the latter and use Emscripten 4.0.21 with the instructions in `upstream/mediabunny-1.65.0/packages/aac-encoder/README.md` to rebuild or relink the AAC module. Run the upstream workspace build, install the rebuilt extension in Qut's `web` project, regenerate the embedded bundle and rebuild Qut.
