---
name: qut
description: Edit or review local footage with Qut, including pause removal, vertical reframing, shot-level revisions, captions, sound design and MP4 export. Use for requests to cut video or work on a Qut timeline. 剪辑本地视频、收紧停顿、修改镜头或导出成片。
---

# Qut

Turn an editing request into a local, editable timeline. Use the same commands in Cursor and Codex. Keep the source footage and earlier revisions intact. Match the requested scope, from a plan or preview to a finished export.

Respond in the user's language. Keep spoken language, caption language and Studio language independent. Preserve names and subtitle text unless translation is requested. Keep JSON keys and CLI flags in English. Studio follows the browser with English fallback. Append `?lang=en`, `?lang=ja` or another supported locale to the printed URL to request a UI language without changing the edit.

## Find the engine

Run `qut doctor` and `qut help`. If the command is missing, check the release binary in this checkout, `~/.local/bin/qut` or `qut.exe` next to the project. With a source checkout and Rust, build using `cargo build --release --locked`. Use the actual executable path for the rest of the task.

Read `data.backend`. The default is `apple` on macOS, `mf` on Windows and `web` on Linux. Test native media before suggesting a browser. For Web, check for conflicts and the installation budget in `data.web`. If needed, `qut add web` expands the offline pack. Verify `qut doctor web`. Select it with `QUT_BACKEND=web` for the current job only. Respect explicit codec and engine choices.

处理带声的访谈或口播，可先执行 `qut roughcut FILE` 只读查看保留区间，确认后用 `qut roughcut FILE NEW.json --db -38 --min-ms 500 --pad-ms 120` 生成工程。默认收紧至少半秒的低音量段，两端各留 120 毫秒。`start` 是源起点，`at` 是成片起点。它按 20 毫秒窗口测音量，不能识别台词。遇到轻声、背景音乐或刻意停顿要复听切点。上限 20 分钟、200 镜头，全静音或缺音轨时改用 `init`。

简单起剪可用 `qut init FILE NEW.json`。多镜头按 `qut help` 的格式直接写 UTF-8 JSON。素材路径相对工程，尽量把工程和素材放在一起。保留原片和已有工程，所有输出使用新路径。局部改动用 `qut patch OLD.json CHANGES.json NEW.json` 在同目录生成新版本。

- 时间全部用整数工程帧。总帧数等于各镜头 `frames` 之和减去 `dissolve` 之和。后一个镜头带叠化。源片 `start` 和 `take` 也是工程帧，慢放时 `take` 小于 `frames`。定格用 `freeze:true`，省略 `take`，该段原声静音。
- `from` 和 `to` 为覆盖画布后的缩放与归一化焦点。横转竖时，即使缩放为 1，两侧也会被裁掉。检查人物、动作对象及字幕安全区，必要时切镜或移动焦点。
- 字幕、贴图、画中画、声音分别用图层。用 `on` 绑定镜头 ID，`offset` 可为负。音效对齐动作发生帧，音乐与原声混合要留余量。视觉层的 `rect` 为归一化左边、上边、宽和高。

## 预检和交付

1. `qut compile EDIT.json` 检查结构和路径。用 `qut doctor project EDIT.json --codec h264` 校验素材范围并按实际画幅试导开头至多一秒。需要 H.265 时用 `hevc`。若返回 `data.render_env.QUT_BACKEND` 为 `web`，后续处理这个工程时设置该环境变量。
2. 用 `qut plan EDIT.json` 的 `at` 核对切点和图层。对较晚的关键动作可用 `qut preview EDIT.json SHOT_ID NEW.mp4` 局部检查。需要交互审片时用 `qut studio EDIT.json --no-open`，保持进程并提供它打印的本地地址。
3. 用 `qut render EDIT.json NEW.mp4 --codec h264` 导出，保持与试导一致的编码。对成片再次 `probe` 和 `sheet`，核对总时长、尺寸、轨道、字幕和关键动作。音轨存在只能说明有轨道。涉及声音同步时，实际听取或采样核验，明确仍未验证的部分。
