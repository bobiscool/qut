---
name: qut
description: Edit or review local footage with Qut, including pause removal, vertical reframing, shot-level revisions, captions, sound design and MP4 export. Use for requests to cut video or work on a Qut timeline. 剪辑本地视频、收紧停顿、修改镜头、导出成片，或从剪辑对话和审片反馈蒸馏可复用的检查方法。
---

# Qut

Turn an editing request into a local, editable timeline. Use the same commands in Cursor and Codex. Keep the source footage and earlier revisions intact. Match the requested scope, from a plan or preview to a finished export.

Respond in the user's language. Keep spoken language, caption language and Studio language independent. Preserve names and subtitle text unless translation is requested. Keep JSON keys and CLI flags in English. Studio follows the browser with English fallback. Append `?lang=en`, `?lang=ja` or another supported locale to the printed URL to request a UI language without changing the edit.

## Find the engine

Run `qut doctor` and `qut help`. If the command is missing, check the project directory and `~/.local/bin` for a downloaded executable. Use the [prebuilt Qut binaries](https://github.com/bobiscool/qut/releases/latest) for the host OS and architecture. Verify the SHA-256 checksum against the same release before running it. On macOS and Linux, give the file execute permission. Use the actual executable path for the rest of the task.

Read `data.backend`. The default is `apple` on macOS, `mf` on Windows and `web` on Linux. Test native media before suggesting a browser. For Web, check for conflicts and the installation budget in `data.web`. If needed, `qut add web` expands the offline pack. Verify `qut doctor web`. Select it with `QUT_BACKEND=web` for the current job only. Respect explicit codec and engine choices.

## Learn from review

When asked to distill an editing conversation, reuse lessons or infer review criteria, follow [the distillation workflow](references/distill.md). Include earlier decisions and later corrections as well as frame notes. Use `qut distill edit.json` for current context. For revisions, consult an existing project decision file. For a new film, use only applicable checks after reviewing `qut distill edit.json --checks` for privacy. When an editor describes a reusable method, capture the concrete steps and a playback test as a `technique`. If they request reuse across projects, save the selected technique with `qut techniques save edit.json ID`. For later edits, search `qut techniques find KEYWORD` in the user’s language before planning the relevant sequence. If a separate craft collection is provided, also search `qut techniques from LIBRARY KEYWORD`. Match by intent, then test on a short preview. Keep preferences and unverified hypotheses local to their original project. Do not automatically copy raw chats.

## Make the cut

1. Inspect each source with `qut probe FILE` and `qut sheet FILE contact.jpg`. Check motion and sound near important cuts. Nine stills can miss a gesture.
2. Use `qut init FILE edit.json` for a full take. For a talking-head cut, first inspect `qut roughcut FILE`. Review the proposed ranges, then use `qut roughcut FILE edit.json --db -38 --min-ms 500 --pad-ms 120`. This measures audio level. Check for lost soft speech and preserve deliberate pauses.
3. For creative edits, write a UTF-8 JSON project from `qut help`. Use stable shot IDs, relative paths and integer project frames. Source duration is `take`, output duration is `frames`. Attach layers with `on` and a signed `offset`. A dissolve belongs to the incoming clip and shortens the total duration.
4. For revisions, patch just the affected IDs into a new sibling file. For example, save `{"reach":{"frames":48}}` as `change.json` and run `qut patch edit.json change.json v2.json`. Preserve `take` when slowing a shot. Changing `frames` alone on a clip with implicit `take` changes the source range.
5. Read [the detailed editing reference](references/editor.md) for multi-track work, timing rules, advanced fields and recovery.

## Verify and deliver

- `qut compile edit.json` checks structure and paths. `qut plan edit.json` checks media and resolves every `at`. Confirm the intended frame count, including overlaps.
- `qut doctor project edit.json --codec h264` tests up to the first second. Apply any returned `render_env` to subsequent commands. Preview later cuts with `qut preview edit.json SHOT_ID shot.mp4`.
- For interactive review, run `qut studio edit.json v2.json --no-open` and share the printed loopback URL while the process is live. For frame and point feedback add `--notes`. Read `qut notes edit.json` when working from feedback. After verifying each fix in the new preview, run `qut notes edit.json resolve ID "What changed"`. Leave uncertain or unverified items open. Use `qut notes edit.json reopen ID` if a fix needs further work. For offline review use `qut review review-folder edit.json v2.json`.
- For delivery, run `qut render edit.json final.mp4 --codec h264` or the requested codec. Probe the result, inspect the picture and check sound around edit points. Link the project and requested outputs. Report any checks you could not run.
