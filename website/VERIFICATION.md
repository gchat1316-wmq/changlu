# Launch verification

Verified on 2026-11-08, macOS / Apple Silicon.

## Demo project

- `cap-cli project validate`: valid, all required media present, duration 24 seconds.
- Native editor opened the project and displayed editable titles, six caption entries and a multitrack timeline. The 4-second preview showed the intended layout and bilingual captions.
- `cap-cli export`: 720 / 720 frames completed; FFprobe confirmed H.264 + AAC, 1920 × 1080, 30 fps, 24.000 seconds. Frames at 4, 10, 17 and 23 seconds were visually checked.
- Source artwork and NOVA branding are original fictional demonstration content. Captions are authored sample text, with no word-level speech alignment. Music is a 24-second excerpt of the maintainer-provided `friendly-welcome` track, mixed at -18 dB with fades. Audio was checked technically, without automatic playback or microphone recording.
- Public ZIP was generated from a separate clean project, not from the live project after manual editing. It contains no keys, account configuration or private recordings.

## Website

- HTTPS custom domain: `capwise.qiaomu.ai`, Cloudflare Worker `capwise-website`.
- Desktop 1512 px and mobile 390 × 844 layouts checked; mobile document width was exactly 390 px with no horizontal overflow.
- Gallery selection, ArrowRight keyboard selection, screenshot enlargement and Escape dismissal passed. FAQ expansion passed.
- Follow and reward dialogs displayed their respective canonical QR assets. Copy-install action reported successful clipboard copy.
- Build checks local linked resources, public Umami ID, valid JSON-LD, generated CSP hash and a cache version derived from HTML and all public assets.
- Scoped Biome, Prettier, JavaScript syntax and Python compile checks passed. No native source files changed in this launch work, so Rust gates were not run.
- Structured data, Open Graph card, sitemap, robots, manifest, offline fallback and service worker included. Offline fallback is a website notice, not an offline native-app installer.
- Cloudflare's existing beacon injection is allowed by the site's CSP using the origins in [Cloudflare's documented CSP requirements](https://developers.cloudflare.com/fundamentals/reference/policies-compliances/content-security-policies/).

## Analytics

- Unique Umami property created through its authenticated dashboard: `b16b78e3-7c93-49df-8495-078eba543e57`.
- Production browser visited `/?qa=launch-20261108-capwise` and sent event `launch-qa-20261108-capwise` at **2026-11-08 15:54:40 UTC**.
- Read back the exact event name, `capwise.qiaomu.ai` domain and matching time in that property's Realtime dashboard. This is QA traffic, not an adoption metric.
- VPS registry appended after a timestamped backup; no analytics database access or changes.

## Installation handoff

- Downloaded the public **v0.3.0** `Capwise.dmg` from GitHub.
- SHA-256 matched release checksums: `f844ff63d2a29d3b920d4f452e220146805a3762619f353001a3c497778e2447`.
- Read-only mount; `codesign --verify --deep --strict`, `spctl` app assessment, `stapler validate` and DMG Gatekeeper assessment passed. Source: Notarized Developer ID.
- Image unmounted afterward. Existing installation, projects, preferences and Keychain were not replaced or cleared. Download links intentionally follow the latest release; future binaries need their own verification.

## 2026-12-13 · 跨平台官网

- 正式域名 `capwise.qiaomu.ai`。从干净提交 `6dcdeba554fd70b518bbcb01731d90b7a49b8700` 构建。Nginx 静态版本 `42e70dc7e35b`。首页 SHA-256 为 `40f90760e0b0610e2a73fb397ea80a454b177864d7ec013930664d55421dc0ef`。
- 18:53 UTC 从公网回读 40 个文件，内容与构建结果一致。配乐库仍独立部署，目录返回 54 首曲目。旧首页版本 `18c9e12ab56e` 与旧 CSP 配置均保留。
- Chrome 检查 320 至 2560 像素的 13 种视口宽度。检查指针动效、暂停、减少动态效果、24 秒视频播放与关闭、键盘切图、弹窗、复制、FAQ、移动导航和离线页。无脚本检查在本地构建执行。未做手机真机验收。
- 演示链接使用显式事件上报。自动事件脚本会接管链接跳转。在真实脚本响应后检查弹窗仍打开，按 Escape 关闭，播放停止。
- Umami 站点 `b16b78e3-7c93-49df-8495-078eba543e57`。API 读回 `https://capwise.qiaomu.ai/?qa=capwise-3d-1797187999578` 的页面访问，时间 `2026-12-13T18:53:22.332Z`。
- 完整读取 Windows 和 Linux 的 `v0.3.27-platform-preview.1`、Intel Mac 的 `v0.3.26-platform-preview.1` 和 Apple Silicon 的 `v0.3.26`。四个安装包的 SHA-256 均匹配 GitHub Release 附件摘要。未安装或重新发布客户端。

## 2026-12-13 · 分层镜头与实机图

- 使用隔离配置在 macOS 上运行灵录 0.3.26。解压公开工程，再采集音频、字幕、文字剪辑、画面、助手与导出窗口。移除主页和 README 旧工程的十份截图与封面文件。
- `cap-cli project validate` 确认工程有效，时长 24 秒。录屏来自 Chrome 中实际运行的首页和公开配乐库。字幕、译文和字级时间由演示工程提供。没有采集语音。
- `cap-cli export` 导出视频。FFprobe 确认 1728 × 1080、30 fps、H.264、AAC、24 秒。检查镜头拆解、搜索、试听和结尾画面。
- 本地 Chrome 检查 320 至 2560 像素的 13 种视口。覆盖指针、暂停、拆解、静帧回退、四个图库标签、四张功能图的二次放大和三个章节。分段播放测试按请求的字节范围返回 HTTP 206。

## 2026-12-13 · 录后工作台

- 在 macOS 灵录 0.3.26 的隔离配置中回放动态壁纸教程。仅采集编辑窗口。屏幕操作来自浏览器，点击轨迹按录制脚本重建。自动缩放生成了 4 个 auto 片段。7 条双语字幕和字级时间由人工编写，没有测试模型识别与翻译。
- 「按文字剪辑视频」列出 3 处口水词。应用建议后，客户端报告 4 段、58 字、21.53 秒。下载工程保留原始 24 秒，以便比较。
- 从公开压缩包解压后运行安装版 cap-cli。工程检查返回 valid。单独导出双语 SRT 和 1080p MP4。用工程副本测试批量导出，两个文件均为 24 秒。
- 本地 Chrome 覆盖 320 至 2560 像素的 13 种视口。测试实机回放与暂停、五个标签、四个命令、四张功能图放大、三个视频章节、无脚本与减少动效。对比片尾五个时刻的像素，检查暂停、鼠标和方向键。移动布局用浏览器模拟。

## 2026-12-13 · 旁白与完整截图

- 实机为 macOS 灵录 0.3.27。隔离配置中截取提词器跟读、封面设计和其余八个工作台状态。封面使用动态壁纸教程末段画面。
- 豆包云舟合成 7 句男声。按返回的时间定位字词，把讲解与原配乐分轨保存。解压后用 cap-cli 检查工程并重新导出双语 SRT，比对原件。
- 灵录清理「嗯、呃、啊」后三处剪切得到 4 段。时间线从 24 秒缩为 21.17 秒，导出 MP4 为 21.2 秒。两版综合响度为 −16.9 和 −16.3 LUFS。真峰值均低于 −1 dBTP。
- Chrome 验证原片、剪后成片、再切回原片。检查音频解码、默认静音状态和当前视频链接。检查六张图的边缘、比例、灯箱切换和细节放大。手机尺寸由浏览器模拟。
- 曲库用线上目录构建。核对 54 首的目录字节一致。检查首页和曲目页的播放、暂停、进度定位、搜索和切歌。

## 2026-12-13 · 主标题与口水词删除线

- 官网首屏、分享卡与 README 使用「录屏结束，剪辑自动搞定」。
- 对照同一工程的两张实机图。清理前用黄色高亮，清理后原生转写面板显示三处删除线。工作台与功能区默认用剪后图。
- Chrome 在 1440、390 和 320 像素下检查灯箱。点击「查看细节」，三处删除线都在可视范围内。三条原句分别从原片的 3.5、6.6 和 12.3 秒开始播放。
