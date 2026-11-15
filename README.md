# Qut

一个让 AI 操作、让人审片的本地剪辑器。AI 写 JSON，Rust 把镜头、转场和音轨算成按帧定位的时间线，macOS 负责合成与编码。Studio 跟随工程更新，浏览器只管播放和查看轨道。

当前版本为 macOS Apple Silicon 开发版。CLI、审片页、监视服务和原生桥接代码都装在一个可执行文件里。运行时依赖 macOS 公开框架，不需要安装 FFmpeg、Node.js、Python、iMovie 或模型。推理由调用它的 AI 负责。

