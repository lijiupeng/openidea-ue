<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="src-tauri/icons/source/openidea-wordmark-dark.svg">
    <img src="src-tauri/icons/source/openidea-wordmark.svg" alt="OpenIDEA" height="56">
  </picture>
</p>

<p align="center">
  OpenIDEA UE — the Unreal Engine edition of OpenIDEA.
</p>

<p align="center">
  English · <a href="README.zh-CN.md">简体中文</a> · <a href="README.tr.md">Türkçe</a> · <a href="README.ru.md">Русский</a> · <a href="README.ja.md">日本語</a> · <a href="README.ar.md">العربية</a>
</p>

<p align="center">
  <a href="https://github.com/lijiupeng/openidea-ue/releases/latest"><b>Download</b></a>
  &nbsp;·&nbsp;
  <a href="docs/en/languages/unreal.mdx">Unreal Engine docs</a>
  &nbsp;·&nbsp;
  <a href="#openidea-ue">UE features</a>
  &nbsp;·&nbsp;
  <a href="#build-from-source">Build from source</a>
  &nbsp;·&nbsp;
  <a href="#upstream">Upstream</a>
</p>

## OpenIDEA UE

OpenIDEA UE is a fork of the open-source [OpenIDEA](https://github.com/l0ng-ai/openidea) project, turned into an **Unreal Engine edition**: it keeps everything OpenIDEA does (the IntelliJ IDEA keymap and tool windows, 60+ languages, debugger, Git, terminal, database and HTTP clients) and adds UE-specific fixes and optimizations for working on Unreal Engine projects (UEC++):

- **Unreal projects as a first-class project type.** A folder with a `.uproject` is detected as an Unreal Engine project. The Project tool window switches to an **Unreal** pane that hides UBT's generated folders (`Binaries`, `Intermediate`, `Saved`, `DerivedDataCache`) and generated solution files, and shows the engine the project's `EngineAssociation` resolves to. Unreal's `.sln` no longer triggers .NET run configurations.
- **Run and debug Unreal.** Three run configurations — **Unreal Editor**, **Unreal Game** (`-game`) and **Unreal Server** (`-server`) — start the registered `UnrealEditor.exe` with the project, debugged through `lldb-dap`.
- **clangd knows UEC++.** On opening an Unreal project, OpenIDEA runs UnrealBuildTool's `GenerateClangDatabase` mode in the background, writes `compile_commands.json` into the project's build cache, and points clangd at it (`--compile-commands-dir`). Completion, navigation, diagnostics and refactorings then use the project's real engine includes, UHT generated headers and target macros. The database is refreshed when sources or UHT-generated headers change, and your own `compile_commands.json` or `.clangd` database always wins.
- **clangd and lldb-dap built in.** The UE edition ships with clangd and lldb-dap built in, so C/C++ code intelligence and native debugging work without installing anything.

See the [Unreal Engine documentation](docs/en/languages/unreal.mdx) for details, and [docs/](docs/en/introduction.mdx) for the full documentation site (English and Simplified Chinese).

## Upstream

OpenIDEA UE is based on [l0ng-ai/openidea](https://github.com/l0ng-ai/openidea), the open-source IDE inspired by IntelliJ IDEA, licensed under Apache 2.0. This repository is a fork: the upstream project provides the IDE core, the language support and the plugin ecosystem; this fork adds Unreal Engine support and optimizations.

## Build from source

OpenIDEA is a Tauri 2 app: a Rust backend (`crates/`, `src-tauri/`) and a React + TypeScript frontend (`src/`). You need both toolchains (Rust ≥ 1.96, Node 22.22.2+, pnpm 11, Tauri system dependencies).

```bash
git clone https://github.com/lijiupeng/openidea-ue.git
cd openidea-ue
pnpm install
pnpm tauri dev
```

See [Development setup](docs/en/contribute/setup.mdx) for prerequisites, checks and common pitfalls.

## Features inherited from OpenIDEA

- Editor, code insight, debugger, Git, terminal, database and HTTP clients for 60+ languages; builds for macOS, Windows and Linux.
- The IntelliJ IDEA way of working: keymap, tool windows, Search Everywhere, `Alt+Enter` quick fixes.
- Sandboxed WebAssembly plugins: actions, completion, quick fixes, tool windows, custom editors, themes, file icons and languages.
- AI coding agents in a tool window, with the IDE's own tools exposed through the built-in MCP server.
- Remote development over SSH or in dev containers through `openidea-server`.

## Benchmark

Opening [freqtrade](https://github.com/freqtrade/freqtrade) (Python, ~770 files)
with warm caches, median of 5 runs (upstream OpenIDEA measurement):

|                             | OpenIDEA          | IntelliJ IDEA 2026.2.3 |
| --------------------------- | ----------------- | ---------------------- |
| Window with the project     | **0.9 s**         | 3.1 s                  |
| Ready (CPU settled)         | **1.1 s**         | 13.2 s                 |
| Memory (USS, all processes) | **169 MB**        | 2011 MB                |
| CPU time until ready        | **2.4 s**         | 47.9 s                 |
| Idle CPU                    | **4 %** of a core | 7 % of a core          |
| Quit                        | **0.3 s**         | 5.9 s                  |

A release build of OpenIDEA from upstream `main` and IDEA with default settings and plugins, on
Windows 11, 32-core AMD, 62 GB RAM. IDEA analyses Python more deeply, so "ready" doesn't mean the same work on
both sides. Both are measured from the outside, the same way: see
[`perf/compare`](perf/compare) to run it on your machine and projects.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) and [AGENTS.md](AGENTS.md) for the project rules, coding conventions and checks. Issues and pull requests for this fork go to [lijiupeng/openidea-ue](https://github.com/lijiupeng/openidea-ue/issues).

## License

[Apache 2.0](LICENSE). Bundled third-party assets are listed in [`THIRD_PARTY_LICENSES.md`](THIRD_PARTY_LICENSES.md).

<sub>Not affiliated with JetBrains. IntelliJ IDEA is a trademark of JetBrains s.r.o. OpenIDEA UE is a fork of l0ng-ai/openidea and is not affiliated with or endorsed by the upstream OpenIDEA project.</sub>
