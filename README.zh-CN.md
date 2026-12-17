# Qut

**为 AI 原生剪辑而生。** 我们的目标是让 AI Agent 用 Qut 取代剪映（CapCut）和 Adobe Premiere Pro，完成从素材选择、剪辑、修改到交付的全过程。

## 下载 Qut

**[macOS · Apple 芯片](https://github.com/bobiscool/qut/releases/download/v0.3.0/qut-macos-arm64)  ·  [Windows · x64](https://github.com/bobiscool/qut/releases/download/v0.3.0/qut.exe)  ·  [Linux · x64](https://github.com/bobiscool/qut/releases/download/v0.3.0/qut-linux-x64)  ·  [Linux · ARM64](https://github.com/bobiscool/qut/releases/download/v0.3.0/qut-linux-arm64)**

按平台下载一个可执行文件即可，无需解压、安装 Rust 或自行编译。[版本说明](https://github.com/bobiscool/qut/releases/tag/v0.3.0) · [SHA-256 校验和](https://github.com/bobiscool/qut/releases/download/v0.3.0/SHA256SUMS) · [English](README.md)

![Qut《The Alibi》十轨剪辑时间线，播放头停在杯子下落的第 94 帧](docs/qut.png)

[查看十轨工程](demo/alibi-10.json) · [复现宣传图](docs/0.3.md#ten-track-poster)

[English](README.md) · [点评、蒸馏和技巧库](#从点评到可复用的剪辑技巧) · [技术原理](docs/architecture.md) · [0.3 验收记录](docs/0.3.md) · [GPLv3](LICENSE)

## 从一句话到一条成片

“猫伸爪子时再慢一点，杯子碎裂的声音还是比反应镜头早两帧。”

在[示例工程](demo/alibi.json)里，AI 只需提交 `{"reach":{"frames":48}}`。伸爪子的镜头从 36 帧变成 48 帧，碎裂声从第 106 帧移到第 118 帧，依然比第 120 帧的反应镜头早两帧。末尾的字幕也跟着镜头移动。

1. **AI 决定剪什么。** Cursor、Codex 等调用方看素材、听声音、写 JSON。Qut 不内置大模型。
2. **Rust 计算时间线。** 以工程帧为单位，扣除转场重叠，根据镜头 ID 和偏移量定位音效、字幕、贴图和画中画。
3. **本机媒体后端负责合成。** macOS 用 AVFoundation，Windows 用 Media Foundation 与 GDI+，Linux 通过已有浏览器使用 WebCodecs。按同一份计划解码、合成、混音和编码。
4. **人审片、AI 改版。** Studio 热更新草稿，`preview` 只看片段，`patch` 另存改动，`render` 导出完整 MP4。原始素材保持不变。

## 0.3 版

对口播或访谈素材，先用 `qut roughcut input.mp4` 只读分析，再用 `qut roughcut input.mp4 edit.json` 写新工程。默认每 20 毫秒测一次音频均方根电平，收紧低于 −38 dBFS 且至少持续 500 毫秒的停顿，声音两端各留 120 毫秒。用 `--db -38 --min-ms 500 --pad-ms 120` 调整。适用于带音轨、时长不超过 20 分钟的视频，最多 200 段。它只按音量判断，音乐和底噪也会影响结果。检查 `clips` 里的源起点 `start`、剪辑后起点 `at` 和长度 `frames`，再审听切点。


- **macOS Apple Silicon** 默认用 [AVFoundation](https://developer.apple.com/documentation/avfoundation/composite-assets) 处理音视频，用 Core Graphics、Core Text 和 Core Animation 叠图与排字，无需 iMovie 和 FFmpeg 命令行。
- **Windows x64** 默认使用 Media Foundation 读写音视频，由 GDI+ 合成画面。需要系统媒体组件。原生导出已通过 [Windows CI](https://github.com/bobiscool/qut/actions/runs/49759632486)。
- **Linux x64 / ARM64** 使用 `web` 扩展及本机已有的 Chrome 或 Edge。Mac 和 Windows 可显式设置 `QUT_BACKEND=web`。各平台验证范围见[当前记录](docs/0.3.md)。
- **体积上限**按每台机器的程序文件和展开后的全部扩展合计计算，严格小于 4,000,000 字节。压缩的离线扩展包已计入程序。另计已有操作系统、浏览器、字体、用户工程、缓存及临时文件。若机器缺少浏览器，Qut 会提示缺项，不会下载浏览器。内存消耗另计。

## 快速开始

[下载对应的可执行文件](#下载-qut)，在下载目录打开终端。运行前可用 [SHA256SUMS](https://github.com/bobiscool/qut/releases/download/v0.3.0/SHA256SUMS) 核对文件。当前版本没有 Apple Developer ID 公证或 Windows 发行商签名。

**Windows x64** 在 PowerShell 执行 `.\qut.exe doctor`。默认使用系统的 Media Foundation，需要 Windows 媒体组件。

**macOS 或 Linux** 将下载的文件重命名为 `qut`，然后执行以下命令。

```sh
chmod +x ./qut
./qut doctor
```

以下示例假设 `qut` 已在 `PATH` 中。也可以在程序所在目录把命令中的 `qut` 换为 `./qut` 或 `.\qut.exe`。Linux 首次使用需运行 `./qut add web` 离线展开内置扩展，再运行 `./qut doctor web` 检查已安装的 Chrome 或 Edge。

`doctor web` 的 `avc` 和 `video_decoder` 应均为 true。浏览器可执行文件找不到时，将 `QUT_BROWSER` 设置为绝对路径。实际源片能否解码还需执行 `plan`。用 `qut remove web` 卸载。默认安装到 `~/.qut/addons/web.js`，Windows 使用 `%LOCALAPPDATA%\.qut\addons\web.js`。可指定 `QUT_HOME`。文件冲突时不覆盖，跨版本更新可先用旧程序卸载再安装。

```sh
qut init source.mp4 edit.json
qut studio edit.json
```

Studio 和离线审片页支持英语、简体中文、繁体中文、日语、韩语、西班牙语、法语、德语、葡萄牙语。默认跟随浏览器，未匹配时使用英语。右上角可以切换，也可在链接后加 `?lang=en` 指定英语。切换界面语言不会翻译项目名或字幕。

Studio 自动打开默认浏览器，只监听 127.0.0.1。用 `--no-open` 可以只打印地址。AI 修改工程或已引用素材后，预览自动更新。编译失败会保留上一次成功画面并显示错误。空格播放暂停，左右逐帧，上下跳至相邻镜头。按 Ctrl-C 退出服务。预览缓存位于系统临时目录，新版替换旧版，退出时最后一版可能保留到系统清理。

在另一个终端里执行以下操作。命令以 JSON 返回结果，失败退出码非零，输出文件必须是新路径。

```sh
qut probe source.mp4
qut sheet source.mp4 contact.jpg
qut compile edit.json
qut plan edit.json
qut doctor project edit.json --codec hevc
qut preview edit.json main shot.mp4
qut render edit.json final.mp4
qut review review-folder edit.json
```

用 `qut render edit.json excerpt.mp4 --start 90 --frames 60` 可按工程分辨率导出第 90 至 149 帧，保留音轨和叠加层。帧号从 0 开始。省略 `--start` 从头导出，省略 `--frames` 导出至片尾，超出工程范围会报错。

`compile` 检查工程、帧位和文件路径，可在没有渲染后端时运行。`plan` 还检查轨道和素材范围。它也返回每个镜头或图层的实际起始帧。先看 `sheet` 的九宫格，再看局部 `preview` 的动作和声音，最后用 `render` 输出全分辨率。Studio 保存的是预览，长边通常限制在 1280 像素。`review` 输出可离线打开的 index.html 和旁边的全分辨率 MP4。分发审片目录前仍应核对片中内容、工程名和轨道名。

## 从点评到可复用的剪辑技巧

审片时可以直接指着画面说“这里跑得不对”。AI 可以回到这一帧，核对动作和声音，修改后留下说明。你在讨论中教给 AI 的剪法，也可以单独存在本机，供下一部片子查用。

> 先运行 `qut help`，确认包含 `--notes`、`notes`、`distill` 和 `techniques`。如果下载的版本缺少命令，请按[开发者构建](#开发者构建)编译当前源码，使用 `./target/release/qut`。同时更新 [Qut 的 AI 剪辑指引](skills/qut/)，让助手知道什么时候读点评和查技巧。

### 1. 在 Studio 指出问题

```sh
qut studio edit.json --notes
```

默认预览只读。加上 `--notes` 后，画面和时间轴都能留点评。加上 `--no-open` 可让助手拿到本机链接，在侧边栏打开。

| 想做什么 | 操作 |
| --- | --- |
| 指出某只手或某个人 | 点画面，播放器暂停并记录当前帧和点位。黑边不计入坐标 |
| 标记节奏、对白或整帧 | 点时间轴上的「点评」轨，或按 **M** 锁定当前帧 |
| 写下意见 | **Enter** 保存，**Shift + Enter** 换行。输入法选字期间不会提交 |
| 回看 | 点标记回到原帧。相邻点评可能合并显示，连续点击轮换，也可展开列表逐条选 |
| 看修改进度 | ✓ 表示这条已处理。点开看说明。相邻点评中只有部分完成时，仍能查看未完成项 |

点评写入工程旁的 `edit.json.qut-notes.jsonl`，保留编号、预览版本、帧率、原帧号、镜头 ID、镜头内偏移、文字和可选点位。点位以画面左上为原点，包含比例及预览像素。换版后，时间轴标记仍保留原帧号。

### 2. 让 AI 复查并打勾

可以对正在剪片的助手说“读一下未解决的点评，逐条复查，改好的打勾，找不到对应画面的先留着”。提交点评只写本机文件，不会自动唤醒已结束的对话。

```sh
qut notes edit.json
qut notes edit.json resolve NOTE_ID "已换成侧面全景，逐帧确认脚落地后没有滑动"
qut notes edit.json reopen NOTE_ID
```

第一条返回 `data` 数组。将 `NOTE_ID` 换成相应的 `id`。第二条用于复查通过后，第三条只在需要重开时使用。Studio 自动刷新状态，原点评保留。两条点评即使在同一帧，也能分别处理。

### 3. 从整段剪辑对话蒸馏经验

> 帮我复盘这次从第一版到定稿的对话。保留改口、被否掉的方案和原因。把我讲过的具体剪法整理成技巧，把能复用的验收问题单列。定位不准的先别打勾。

助手阅读你提供的上下文，按[决策文件格式](skills/qut/references/distill.md)整理成 `edit.json.qut-decisions.json`。Qut 将这些记录与时间线和点评对照。它不会自行读取聊天数据库、训练模型或改动成片。

| 类型 | 作用 | 示例 |
| --- | --- | --- |
| `project` | 本片决定 | 这次保留开头的长镜头 |
| `technique` | 用户描述的具体剪法 | 一个转身穿过多个地点 |
| `check` | 下次可复用的验收问题 | 换景前后，肩线和旋转方向是否连续 |
| `candidate` | 待核实的意见或假设 | 描述的是脚，标到的画面却只有脸 |

```sh
qut distill edit.json
qut distill edit.json --checks
```

第一条在没有决策文件时也能用。看 `data.review.open` 获取未解决数量。每条点评的 `current` 按镜头 ID 和镜头内偏移定位，给出当前帧、区间、速度、片段音量及并行声音层。镜头被删、偏移越界或帧率不同时返回 `null`。同一位置也可能已换素材，仍需看画面、听声音。改口时用 `supersedes` 指向旧决定，旧编号会进入 `retired`，原始依据留在文件中。

第二条只返回 `data.checks` 和格式版本。每项包含适用条件、操作与验收方法。比如遇到“跑步不对”，可以分别检查步频、脚和地面的相对位移、落脚与鼓点。即使倍速很高，人物仍可能在原地踏步。

### 4. 把用户教过的剪法留到下一部片子

用户只要讲清做法，不必知道术语。比如“转身做到一半就换地方，下个地点接着转，别从头再来”。助手可以整理成下面这份最小决策文件。已有文件时追加条目，保留之前的决定。

```json
{
  "version": 1,
  "decisions": [{
    "id": "turn-example",
    "scope": "technique",
    "name": "转身换景",
    "tags": ["回头", "动作匹配"],
    "evidence": "用户要求跨地点接完同一次转身。",
    "when": "想让一次转身穿过几个地点时",
    "action": "按起转、侧脸、回望取段，对齐眼线和肩线，在动作中硬切。",
    "verify": "静音逐帧看，转动方向一致，动作没有重启。"
  }]
}
```

```sh
qut techniques save edit.json turn-example
qut techniques find 转身
qut techniques
```

保存后可在其他目录搜索，原影片不用打开。搜索会匹配编号、名称、标签、适用条件、操作和验收方法。重复保存相同内容不会新增副本。同编号内容不同时会报错，换新编号即可保留两种做法。下次可以直接说“用上次那个转身换景，先查我的技巧库，试剪这一段”。

技巧库默认在 macOS 和 Linux 的 `~/.qut/techniques/`，Windows 在 `%LOCALAPPDATA%\.qut\techniques`。设置 `QUT_HOME` 后改用其下的 `techniques` 目录。只保存明确选中的技巧，省去原话依据、点评编号和项目路径字段。**自由文本仍可能含隐私**，保存和分享前请检查。新项目的要求优先，旧项目的角色、时长、预算和发布授权不会随技巧继承。

### 5. 从独立的 Qut Craft 仓库查方法

导演调度、摄影、剪辑和声音方法可以放在单独的 `qut-craft` 仓库。假设两个仓库在同一父目录，从 Qut 根目录执行以下命令。

```sh
qut techniques from ../qut-craft
qut techniques from ../qut-craft 转身
```

每个 `techniques/tech-ID.json` 包含 `id`、`name`、`tags`、`when`、`action` 和 `verify`。查询只读，不会把个人技巧同步到独立仓库，也不会把仓库里的方法自动装入个人库。选中办法后先看素材是否合适，再做局部预览。

## 用 Cursor 和 Codex 剪片

让终端能执行 `qut doctor`。把仓库中的 [skills/qut](skills/qut/) 整个目录复制到 `~/.agents/skills/qut`，两个编辑器共用一份。如需仅在当前项目生效，放到项目下的 `.agents/skills/qut`。保留 `references/` 和 `agents/` 子目录。

在 Cursor 中选择 `/qut`，在 Codex 中输入 `$qut`，然后描述素材、时长、画幅和效果。例如“把这段采访剪成 30 秒的竖版，保留原声，给我看两种不同节奏的版本”。Skill 跟随用户的交流语言，字幕语言单独指定。

## 编码与导出

`qut probe source.mp4` 返回源片的 `video_codec` 和 `audio_codec`。工程时间线可以保持不变，默认导出 H.264，指定 `--codec hevc` 可导出 H.265。有音轨时输出 AAC。建议 AI 先按目标编码试导出。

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

[十轨版 The Alibi](demo/alibi-10.json) 在第 94 帧同时用到主画面、画中画回放、动态取景框、标题、字幕、配乐、街道环境音、节奏、拟音和扫频音效。生成素材后，执行 `qut plan demo/alibi-10.json` 查看每层的起止位置，执行 `qut render demo/alibi-10.json demo/ten-track.mp4` 导出十轨版。

[英文样片 The Alibi](demo/alibi.json) 和[三版中文猫咪短片](demo/) 共享一条原创动画素材。只有生成示例输入的脚本使用 Cairo、pkg-config、C 编译器、FFmpeg 和 Python 3，剪辑与成片均由 Qut 直接完成。

```sh
demo/build-fixtures.sh
qut studio demo/01-装睡.json demo/02-慢镜回放.json
```

竖版示例[《谁碰了我的杯子？》](demo/03-谁碰了我的杯子.json) 可在 Studio 中逐帧查看。

在另一终端可试 `qut patch demo/01-装睡.json demo/faster.patch.json demo/03.json`，把对视缩短半秒。用 `qut review out demo/01-装睡.json demo/03.json` 比较结果。

[0.2 验收记录](docs/portable.md) 包括体积、测试边界与复现方法。[0.1 历史报告](docs/verification.md) 和[功能取舍](docs/scope.md) 记录早期范围。

## 开发者构建

参与开发时，使用稳定版 Rust 在仓库根目录执行 `cargo build --release --locked`。macOS 还需要 Xcode 命令行工具和 SDK。产物在 `target/release`。各平台自动构建和源码包见[发布文档](docs/distribution.md)。

## 许可证

Qut 自有代码采用 [GNU GPL 第 3 版](LICENSE)（`GPL-3.0-only`），不附带担保。第三方组件保留各自协议。[发行页](https://github.com/bobiscool/qut/releases/tag/v0.3.0) 提供对应源码及许可文件，详见 [NOTICE.md](NOTICE.md)。
