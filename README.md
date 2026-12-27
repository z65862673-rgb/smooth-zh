<p align="center"><img src="docs/images/banner.webp" width="100%" alt="Smooth 的任务栏：玻璃质感的小岛浮在壁纸上"></p>
<h1 align="center">Smooth 中文版</h1>
<p align="center">基于 <a href="https://github.com/fursonek/smooth">fursonek/smooth</a> 0.6.0（上游提交 <code>f8599a8</code>）</p>

Smooth 是一个用 Rust 写的 Windows 11 shell：一条玻璃质感的漂浮任务栏，加一颗能长成各种面板的胶囊——音乐、计时器、剪贴板历史、待办、通知、日历、开始菜单与搜索、Alt+Tab、快捷设置。它可以替代 Windows 自带的任务栏、开始菜单、Alt+Tab 和快捷设置。一条原生程序，没有浏览器内核，没有后台服务，不需要账号。

**从 0.6.0 起，上游官方已内置简体中文和繁体中文**（一共 16 种语言），这个仓库不再需要汉化补丁，直接同步官方 0.6.0 的源码和发布。旧的 0.5.0 汉化版还在 [v0.5.0-zh](../../releases/tag/v0.5.0-zh) 里。

## 下载

到 [Releases](../../releases) 下载 `smooth.exe`（官方 0.6.0，中文版）就能用（单文件，无需安装）：

```
smooth.exe --try        和系统任务栏并排试跑，不接管按键
smooth.exe              正式运行
smooth.exe --install    复制到“程序”目录，并创建快捷方式
```

- 文件没有数字签名，第一次运行时 Windows 可能会提示
- 需要 Windows 11 x64
- `--quit` 退出，`--restore` 恢复系统任务栏，`--uninstall` 卸载；设置、待办等数据在 `%LOCALAPPDATA%\Smooth`

## 0.6.0 有什么新东西

- **显示桌面按钮**：设置 → 栏 → 岛屿 → 打开「显示桌面」，任务栏右下角就多一个按钮，点一下显示桌面，再点一下窗口全回来，还可以沿任务栏拖动它
- **官方中文**：16 种语言，跟随 Windows 显示语言，也可以在 设置 → 通用 → 语言 里手动选
- Win+N 打开通知，Win+Ctrl+V 调每个应用的音量，Ctrl+Esc 打开开始菜单
- 剪贴板列表可以一键清掉没留的东西；Alt+Tab 里最小化的窗口也有预览图
- 更新说明见 [CHANGELOG.md](CHANGELOG.md)

## 语言

- 默认 `language = "auto"`：系统显示语言是中文时自动显示中文
- 也可以在 设置 → 通用 → 语言 里手动选「简体中文」／「繁體中文」／English／日本語／한국어 等

## 说明

- 本仓库的源码与官方 0.6.0 一致（只把这份中文 README 放在 `README.md`，官方英文原版见 [README.en.md](README.en.md)）
- Release 里的 `smooth.exe` 就是官方 0.6.0 的构建，sha256 与上游 `SHA256SUMS.txt` 一致
- 0.5.0 时的汉化改动（`crates/core/src/zh.txt` 等）已不再需要，可在 `v0.5.0-zh` 标签里查看

## 从源码构建

需要 [Rust](https://rustup.rs) 和 Visual Studio C++ 构建工具：

```
cargo build --release
```

编好的程序在 `target\release`。

## 许可

Smooth 以 [GNU GPL v3](LICENSE) 发布（`crates/motion`、`crates/shapes`、`crates/compose` 为 MIT／Apache-2.0）。版权归原作者所有；本仓库只是同步中文版，与原作者、微软均无关联。天气数据来自 [Open-Meteo](https://open-meteo.com)（CC BY 4.0）。
