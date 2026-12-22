<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="src-tauri/icons/source/openidea-wordmark-dark.svg">
    <img src="src-tauri/icons/source/openidea-wordmark.svg" alt="OpenIDEA" height="56">
  </picture>
</p>

<p align="center">
  OpenIDEA UE — OpenIDEA の Unreal Engine エディション。
</p>

<p align="center">
  <a href="README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.tr.md">Türkçe</a> · <a href="README.ru.md">Русский</a> · 日本語 · <a href="README.ar.md">العربية</a>
</p>

<p align="center">
  <a href="https://github.com/lijiupeng/openidea-ue/releases/latest"><b>ダウンロード</b></a>
  &nbsp;·&nbsp;
  <a href="docs/en/languages/unreal.mdx">Unreal Engine ドキュメント</a>
  &nbsp;·&nbsp;
  <a href="#ue-の機能">UE の機能</a>
  &nbsp;·&nbsp;
  <a href="#ソースからビルド">ソースからビルド</a>
  &nbsp;·&nbsp;
  <a href="#上流プロジェクト">上流プロジェクト</a>
</p>

## OpenIDEA UE

OpenIDEA UE はオープンソースの [OpenIDEA](https://github.com/l0ng-ai/openidea) プロジェクトのフォークで、**Unreal Engine エディション**として仕上げたものです。OpenIDEA のすべての機能（IntelliJ IDEA のキーマップとツールウィンドウ、60 以上の言語、デバッガー、Git、ターミナル、データベースおよび HTTP クライアント）を引き継ぎつつ、Unreal Engine プロジェクト（UEC++）向けの特別な修正と最適化を加えています：

- **Unreal プロジェクトを一級のプロジェクト種別として扱います。** トップレベルに `.uproject` を持つフォルダーは Unreal Engine プロジェクトとして認識されます。プロジェクトツールウィンドウは **Unreal** ペインに切り替わり、UBT が生成するフォルダー（`Binaries`、`Intermediate`、`Saved`、`DerivedDataCache`）と生成されたソリューションファイルを隠し、`EngineAssociation` が解決するエンジンを表示します。Unreal が生成する `.sln` が .NET の実行構成を呼び出すこともなくなります。
- **Unreal の実行とデバッグ。** **Unreal Editor**、**Unreal Game**（`-game`）、**Unreal Server**（`-server`）の 3 つの実行構成が、登録済みの `UnrealEditor.exe` をプロジェクト付きで起動し、`lldb-dap` でデバッグします。
- **clangd が UEC++ を理解します。** Unreal プロジェクトを開くと、OpenIDEA はバックグラウンドで UnrealBuildTool の `GenerateClangDatabase` モードを実行し、`compile_commands.json` をプロジェクトのビルドキャッシュに書き出して clangd に渡します（`--compile-commands-dir`）。これにより補完、ナビゲーション、診断、リファクタリングが、プロジェクトの実際のエンジンインクルードパス、UHT が生成したヘッダー、ターゲットのマクロを使えるようになります。ソースファイルや UHT 生成ヘッダーが変わるとデータベースは自動で更新され、自分で用意した `compile_commands.json` や `.clangd` のデータベースが常に優先されます。
- **clangd と lldb-dap を内蔵。** UE エディションには clangd と lldb-dap が標準で組み込まれており、C/C++ のコードインテリジェンスとネイティブデバッグが追加インストールなしで使えます。

詳しくは [Unreal Engine ドキュメント](docs/en/languages/unreal.mdx) を、ドキュメントサイト全体（英語・簡体字中国語）は [docs/](docs/en/introduction.mdx) をご覧ください。

## 上流プロジェクト

OpenIDEA UE は、IntelliJ IDEA に着想を得たオープンソース IDE である [l0ng-ai/openidea](https://github.com/l0ng-ai/openidea)（Apache 2.0 ライセンス）をベースにしています。このリポジトリはフォークであり、IDE のコア、言語サポート、プラグインエコシステムは上流プロジェクトによるもので、このフォークが Unreal Engine のサポートと最適化を追加しています。

## ソースからビルド

OpenIDEA は Tauri 2 アプリです。Rust バックエンド（`crates/`、`src-tauri/`）と React + TypeScript フロントエンド（`src/`）があり、両方のツールチェーンが必要です（Rust ≥ 1.96、Node 22.22.2 以降、pnpm 11、Tauri のシステム依存関係）。

```bash
git clone https://github.com/lijiupeng/openidea-ue.git
cd openidea-ue
pnpm install
pnpm tauri dev
```

前提条件、チェック、よくある落とし穴は[開発環境](docs/en/contribute/setup.mdx)を参照してください。

## OpenIDEA から引き継いだ機能

- 60 以上の言語に対応するエディター、コードインサイト、デバッガー、Git、ターミナル、データベースおよび HTTP クライアント。macOS、Windows、Linux 向けビルド。
- IntelliJ IDEA のワークフロー：キーマップ、ツールウィンドウ、すべてを検索する操作感、`Alt+Enter` のクイックフィックス。
- サンドボックス化された WebAssembly プラグイン：アクション、補完、クイックフィックス、ツールウィンドウ、カスタムエディター、テーマ、ファイルアイコン、言語。
- ツールウィンドウ内の AI コーディングエージェントと、内蔵 MCP サーバーによる IDE 自身のツール提供。
- SSH または開発コンテナー経由のリモート開発（バックエンドは `openidea-server`）。

## ベンチマーク

キャッシュが温まった状態で [freqtrade](https://github.com/freqtrade/freqtrade)（Python、約 770 ファイル）を
開いた際の 5 回計測の中央値（上流 OpenIDEA の計測値）：

|                                | OpenIDEA             | IntelliJ IDEA 2026.2.3 |
| ------------------------------ | -------------------- | ---------------------- |
| プロジェクトのウィンドウ表示   | **0.9 s**            | 3.1 s                  |
| 準備完了（CPU が安定した状態） | **1.1 s**            | 13.2 s                 |
| メモリ（USS、全プロセス）      | **169 MB**           | 2011 MB                |
| 準備完了までの CPU 時間        | **2.4 s**            | 47.9 s                 |
| アイドル時 CPU                 | 1 コアあたり **4 %** | 1 コアあたり 7 %       |
| 終了                           | **0.3 s**            | 5.9 s                  |

上流プロジェクトの `main` ブランチの OpenIDEA リリースビルドと、デフォルト設定およびプラグインの IDEA を使用し、
Windows 11、32 コア AMD、62 GB RAM 環境で計測しました。
IDEA は Python をより深く解析するため、双方の「準備完了」は同じ作業量を意味するものではありません。
どちらも外部から同じ方法で計測しています。ご自身のマシンやプロジェクトで実行するには [`perf/compare`](perf/compare) を参照してください。

## コントリビュート

プロジェクトのルール、コーディング規約、チェック項目は [CONTRIBUTING.md](CONTRIBUTING.md) と [AGENTS.md](AGENTS.md) を参照してください。このフォークへの issue と pull request は [lijiupeng/openidea-ue](https://github.com/lijiupeng/openidea-ue/issues) に送ってください。

## ライセンス

[Apache 2.0](LICENSE)。同梱されているサードパーティ製アセットは [`THIRD_PARTY_LICENSES.md`](THIRD_PARTY_LICENSES.md) に記載されています。

<sub>JetBrains とは関係ありません。IntelliJ IDEA は JetBrains s.r.o. の商標です。OpenIDEA UE は l0ng-ai/openidea のフォークであり、上流の OpenIDEA プロジェクトとは関係ありません。</sub>
