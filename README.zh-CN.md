<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="src-tauri/icons/source/openidea-wordmark-dark.svg">
    <img src="src-tauri/icons/source/openidea-wordmark.svg" alt="OpenIDEA" height="56">
  </picture>
</p>

<p align="center">
  OpenIDEA UE —— OpenIDEA 的 Unreal Engine 特供版。
</p>

<p align="center">
  <a href="README.md">English</a> · 简体中文 · <a href="README.tr.md">Türkçe</a> · <a href="README.ru.md">Русский</a> · <a href="README.ja.md">日本語</a> · <a href="README.ar.md">العربية</a>
</p>

<p align="center">
  <a href="https://github.com/lijiupeng/openidea-ue/releases/latest"><b>下载</b></a>
  &nbsp;·&nbsp;
  <a href="docs/zh/languages/unreal.mdx">Unreal Engine 文档</a>
  &nbsp;·&nbsp;
  <a href="#ue-特性">UE 特性</a>
  &nbsp;·&nbsp;
  <a href="#从源码构建">从源码构建</a>
  &nbsp;·&nbsp;
  <a href="#上游项目">上游项目</a>
</p>

## OpenIDEA UE

OpenIDEA UE 是开源项目 [OpenIDEA](https://github.com/l0ng-ai/openidea) 的 fork，做成了 **Unreal Engine 特供版**：保留 OpenIDEA 的全部能力（IntelliJ IDEA 风格的快捷键和工具窗口、60 多种语言、调试器、Git、终端、数据库和 HTTP 客户端），并针对 Unreal Engine 项目（UEC++）做了一系列特殊适配和优化：

- **Unreal 项目是一等项目类型。** 顶层目录带 `.uproject` 的文件夹会被识别为 Unreal Engine 项目。项目工具窗口切换到 **Unreal** 面板，隐藏 UBT 生成的目录（`Binaries`、`Intermediate`、`Saved`、`DerivedDataCache`）和生成的解决方案文件，并显示项目 `EngineAssociation` 解析到的引擎版本。Unreal 生成的 `.sln` 也不会再触发 .NET 运行配置。
- **运行和调试 Unreal。** 三个运行配置——**Unreal Editor**、**Unreal Game**（`-game`）和 **Unreal Server**（`-server`）——用已注册的 `UnrealEditor.exe` 启动项目，通过 `lldb-dap` 调试。
- **clangd 懂 UEC++。** 打开 Unreal 项目时，OpenIDEA 在后台运行 UnrealBuildTool 的 `GenerateClangDatabase` 模式，把 `compile_commands.json` 写进项目的构建缓存，并让 clangd 读取它（`--compile-commands-dir`）。补全、导航、诊断和重构因此能拿到项目真实的引擎头文件路径、UHT 生成头文件和目标宏。源文件或 UHT 生成的头文件变化时会自动刷新数据库；你自己提供的 `compile_commands.json` 或 `.clangd` 数据库始终优先。
- **内置 clangd 和 lldb-dap。** 特供版默认内置安装 clangd 和 lldb-dap，C/C++ 代码智能和原生调试开箱即用，无需再手动安装。

详见 [Unreal Engine 文档](docs/zh/languages/unreal.mdx)；完整文档站（中英文）见 [docs/](docs/zh/introduction.mdx)。

## 上游项目

OpenIDEA UE 基于 [l0ng-ai/openidea](https://github.com/l0ng-ai/openidea)——一个受 IntelliJ IDEA 启发、以 Rust 为核心的开源 IDE，采用 Apache 2.0 许可证。本仓库是 fork：IDE 内核、语言支持和插件生态来自上游，本仓库在此基础上加入 Unreal Engine 支持和针对性优化。

## 从源码构建

OpenIDEA 是一个 Tauri 2 应用：Rust 后端（`crates/`、`src-tauri/`）加 React + TypeScript 前端（`src/`），两套工具链都要装（Rust ≥ 1.96、Node 22.22.2+、pnpm 11、Tauri 系统依赖）。

```bash
git clone https://github.com/lijiupeng/openidea-ue.git
cd openidea-ue
pnpm install
pnpm tauri dev
```

前置条件、检查和常见坑见[开发环境](docs/zh/contribute/setup.mdx)。

## 继承自 OpenIDEA 的能力

- 编辑器、代码洞察、调试器、Git、终端、数据库客户端和 HTTP 客户端，支持 60 多种语言；提供 macOS、Windows 和 Linux 版本。
- IntelliJ IDEA 的使用方式：快捷键、工具窗口、随处搜索、`Alt+Enter` 快速修复。
- 沙箱化的 WebAssembly 插件：操作、补全、快速修复、工具窗口、自定义编辑器、主题、文件图标和语言。
- 工具窗口里的 AI 编码智能体，并通过内置 MCP 服务器把 IDE 自身的工具提供给它们。
- 通过 SSH 或开发容器进行远程开发，后端是 `openidea-server`。

## 性能对比

在缓存已预热的情况下打开 [freqtrade](https://github.com/freqtrade/freqtrade)（Python，约 770 个文件），
取 5 次运行的中位数（上游 OpenIDEA 的测量结果）：

|                       | OpenIDEA       | IntelliJ IDEA 2026.2.3 |
| --------------------- | -------------- | ---------------------- |
| 显示项目窗口          | **0.9 s**      | 3.1 s                  |
| 就绪（CPU 平稳）      | **1.1 s**      | 13.2 s                 |
| 内存（USS，所有进程） | **169 MB**     | 2011 MB                |
| 就绪前消耗的 CPU 时间 | **2.4 s**      | 47.9 s                 |
| 空闲 CPU              | 单核的 **4 %** | 单核的 7 %             |
| 退出                  | **0.3 s**      | 5.9 s                  |

测试使用上游 `main` 分支的 OpenIDEA release 构建，以及默认设置和插件的 IDEA，环境为 Windows 11、
32 核 AMD、62 GB 内存。IDEA 对 Python 的分析更深入，所以两边的“就绪”并不代表完成了同样多的工作。
两者都以相同方式从外部测量：可以用 [`perf/compare`](perf/compare) 在自己的机器和项目上复现。

## 参与贡献

项目规则、编码约定和检查见 [CONTRIBUTING.md](CONTRIBUTING.md) 与 [AGENTS.md](AGENTS.md)。本 fork 的 issue 和 PR 请提交到 [lijiupeng/openidea-ue](https://github.com/lijiupeng/openidea-ue/issues)。

## 许可证

[Apache 2.0](LICENSE)。随附的第三方资源列在 [`THIRD_PARTY_LICENSES.md`](THIRD_PARTY_LICENSES.md) 中。

<sub>与 JetBrains 无关联。IntelliJ IDEA 是 JetBrains s.r.o. 的商标。OpenIDEA UE 是 l0ng-ai/openidea 的 fork，与上游 OpenIDEA 项目无隶属关系。</sub>
