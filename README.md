# 畅录 Changlu

畅录是一个带悬浮提词器的开源录屏应用，基于 [灵录 Capwise](https://github.com/joeseesun/capwise/tree/455b47e79884667788e00bd9012e256b06f8064a)。沿用原来的录屏、剪辑和导出流程，扩展了桌面提词器。你可以提前准备多篇口播稿，录制时把当前稿件移到镜头附近，调好窗口大小和背景透明度。

## 下载畅录

[**下载 macOS 安装包 · Apple Silicon**](https://github.com/gchat1316-wmq/changlu/releases/download/v0.3.27/Changlu-0.3.27-macOS-arm64.dmg) · [发布说明与 SHA-256 校验文件](https://github.com/gchat1316-wmq/changlu/releases/tag/v0.3.27)

打开 DMG，把「畅录」拖到「应用程序」文件夹。首次使用时，按系统提示授予录制所需权限。这一版采用本地临时签名，未经 Apple 公证，macOS 可能提示无法验证开发者。也可以按下方步骤从源码构建。

[反馈问题](https://github.com/gchat1316-wmq/changlu/issues)

## 从第一篇口播稿开始

![畅录主窗口，右上角是提词入口](docs/changlu/launcher.png)

1. 在录制主窗口右上角点 **提词**。首次打开即可粘贴正文。标题可以留空，稿库会用正文第一行作为标题。
2. 点 **开始读稿**。拖动顶栏中间的标题区移动窗口，拖动右下角的点阵调整宽度和高度。
3. 拖动右上角的 **透明度** 滑杆。0% 为实色背景，100% 为全透明背景。正文保持清晰，编辑和管理稿件时背景自动恢复实色。
4. 点播放或按空格键开始滚动。单击正文可定位，双击可编辑。按 **C** 切换紧凑模式，再按一次可恢复顶栏。

![畅录朗读窗口。顶部有口播稿入口和透明度滑杆，右下角可拖动缩放](docs/changlu/read.png)

## 管理多篇稿件

点左上角 **口播稿** 打开列表。搜索框会同时匹配标题和正文，列表展示预览、字数和预计朗读时长。点稿件即可切换，点右侧的铅笔可以改标题和正文。复制稿件可以保留原稿另写一版，删除前需要再次确认。

![口播稿列表，包含搜索、新建、编辑、复制和删除操作](docs/changlu/library.png)

标题和正文会自动保存。切换稿件时会一起保存当前稿和稿库，重新打开时恢复上次选中的稿件、窗口位置、大小和透明度。均速滚动和多稿管理可以离线使用。

![口播稿编辑窗口，顶部可填写标题，底部可开始读稿](docs/changlu/edit.png)

## 本地数据

畅录使用独立的应用标识 `com.changlu.app`。macOS 的稿件保存在 `~/Library/Application Support/com.changlu.app/store` 的 `teleprompter` 段。该文件还包含其他设置，请勿公开分享。畅录保留对原单稿字段的读取支持，首次启动不会自动导入 Capwise 的数据。若想沿用原稿，可以打开原应用，将正文复制到畅录。

畅录没有配置上游自动更新。首次录制前请根据系统提示授权屏幕录制、麦克风等所需权限。建议先录几秒回看，确认当前系统和采集方式下的画面与声音。

## 在 macOS 上构建

桌面端使用 Rust 和 GPUI。请准备完整的 Xcode、Rust stable（通过 rustup 安装）、Node.js 24、Git 和 CMake。以下命令在仓库根目录执行。首次构建会在仓库同级准备 `zed-cap`，并下载音视频依赖和本地语音助手。

```sh
export DEVELOPER_DIR=/Applications/Xcode.app/Contents/Developer
export MACOSX_DEPLOYMENT_TARGET=13.3
export CMAKE_POLICY_VERSION_MINIMUM=3.5
export RUSTUP_TOOLCHAIN=stable
bash scripts/prepare-gpui-dependency.sh
node scripts/setup.js
bash apps/desktop-gpui/scripts/release.sh 0.3.27 --local
```

产物为 `apps/desktop-gpui/target/changlu-local/畅录.app`。本地构建使用临时签名，不需要开发者证书或更新签名密钥，未经过 Apple 公证。验证本地安装包或单独运行提词器测试可使用以下命令。

```sh
cd apps/desktop-gpui
bash scripts/verify-capwise-mac.sh "target/changlu-local/畅录.app"
cargo test --locked --bin cap-gpui teleprompter
```

## 来源与许可

本分支在 2026 年 12 月 18 日基于向阳乔木的 [Capwise 0.3.27](https://github.com/joeseesun/capwise/commit/455b47e79884667788e00bd9012e256b06f8064a) 修改。Capwise 源自 [Cap](https://github.com/CapSoftware/Cap)。[上游说明](README.Capwise.md) 中的下载链接对应原版 Capwise。

本仓库把上游的自动发布流程保存在 [upstream-workflows](.github/upstream-workflows)，仅供参考。

畅录新增代码采用 [AGPL-3.0](LICENSE)。按仓库原有许可，`cap-camera*` 和 `scap-*` 系列 crate 保留 [MIT 许可](licenses/LICENSE-MIT)，第三方组件各自保留原许可。
