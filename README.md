<p align="center"><img src="docs/images/banner.webp" width="100%" alt="Smooth 的任务栏：玻璃质感的小岛浮在壁纸上"></p>
<h1 align="center">Smooth 中文版</h1>
<p align="center">Smooth 的简体中文汉化版，基于 <a href="https://github.com/fursonek/smooth">fursonek/smooth</a> 0.5.0（上游提交 <code>54532c4</code>）</p>

Smooth 是一个用 Rust 写的 Windows 11 shell：一条玻璃质感的漂浮任务栏，加一颗能长成各种面板的胶囊——音乐、计时器、剪贴板历史、待办、通知、日历、开始菜单与搜索、Alt+Tab、快捷设置。它可以替代 Windows 自带的任务栏、开始菜单、Alt+Tab 和快捷设置。一条原生程序，没有浏览器内核，没有后台服务，不需要账号。

原版界面只有英文和波兰文，这里补上了简体中文。

## 下载

到 [Releases](../../releases) 下载 `smooth.exe`（中文版，0.5.0）就能用（单文件，无需安装）：

```
smooth.exe --try        和系统任务栏并排试跑，不接管按键
smooth.exe              正式运行
smooth.exe --install    复制到“程序”目录，并创建快捷方式
```

- 文件没有数字签名，第一次运行时 Windows 可能会提示
- 需要 Windows 11 x64
- `--quit` 退出，`--uninstall` 卸载；设置、待办等数据在 `%LOCALAPPDATA%\Smooth`

## 语言

- 默认 `language = "auto"`：系统显示语言是中文时自动显示中文
- 也可以在 设置 → 通用 → 语言 里手动选「中文」／English／Polski／自动

## 汉化了什么

- 新增 `crates/core/src/zh.txt`：513 条界面文案（占位符、快捷键原样保留）
- 日期、星期、月份是中文（如「5月14日 星期四」），相对时间按中文语序（「…后重置」「可用 2h」）
- 设置里的语言下拉框加入「中文」
- 其余界面和行为与上游 0.5.0 一致

完整改动见 [`patches/smooth-zh-0.5.0.patch`](patches/smooth-zh-0.5.0.patch)（相对上游 0.5.0 的 diff）。上游原版说明见 [README.en.md](README.en.md)。

## ⚠️ 自动更新会把中文版覆盖回官方版

Smooth 自带“检查新版本”：上游发布新版本后点「立即更新」，下载回来的是官方版（英文／波兰文）。不想被覆盖，可以在 **设置 → 关于** 里关掉「检查新版本」。

## 从源码构建

汉化版是用 Rust + MinGW（GNU 目标）编译的：

```
cargo build --release --target x86_64-pc-windows-gnu -p smooth-shell
```

要点：

- 需要 Rust ≥ 1.90，以及 MinGW 的 `dlltool` / `as` / `windres`；在 `.cargo/config.toml` 里用 `-C dlltool=<路径>` 指向它们
- 图标资源由 `build.rs` 调用 `windres` 生成（没有资源编译器也能编，只是没图标）
- 也可以按上游的写法用 MSVC 工具链：`cargo build --release`

## 许可

Smooth 以 [GNU GPL v3](LICENSE) 发布（`crates/motion`、`crates/shapes`、`crates/compose` 为 MIT／Apache-2.0）。版权归原作者所有；本汉化版同样以 GPL-3.0 发布，与原作者、微软均无关联。天气数据来自 [Open-Meteo](https://open-meteo.com)（CC BY 4.0）。
