<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="src-tauri/icons/source/openidea-wordmark-dark.svg">
    <img src="src-tauri/icons/source/openidea-wordmark.svg" alt="OpenIDEA" height="56">
  </picture>
</p>

<p align="center">
  OpenIDEA UE — версия OpenIDEA для Unreal Engine.
</p>

<p align="center">
  <a href="README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.tr.md">Türkçe</a> · Русский · <a href="README.ja.md">日本語</a> · <a href="README.ar.md">العربية</a>
</p>

<p align="center">
  <a href="https://github.com/lijiupeng/openidea-ue/releases/latest"><b>Скачать</b></a>
  &nbsp;·&nbsp;
  <a href="docs/en/languages/unreal.mdx">Документация Unreal Engine</a>
  &nbsp;·&nbsp;
  <a href="#возможности-ue">Возможности UE</a>
  &nbsp;·&nbsp;
  <a href="#сборка-из-исходников">Сборка из исходников</a>
  &nbsp;·&nbsp;
  <a href="#исходный-проект">Исходный проект</a>
</p>

## OpenIDEA UE

OpenIDEA UE — это форк открытого проекта [OpenIDEA](https://github.com/l0ng-ai/openidea), превращённый в **версию для Unreal Engine**: сохраняет всё, что умеет OpenIDEA (сочетания клавиш и окна инструментов IntelliJ IDEA, более 60 языков, отладчик, Git, терминал, клиенты баз данных и HTTP), и добавляет исправления и оптимизации для работы с проектами Unreal Engine (UEC++):

- **Unreal-проекты — тип проекта первого класса.** Папка с `.uproject` в корне определяется как проект Unreal Engine. Окно инструментов «Проект» переключается на панель **Unreal**, скрывает генерируемые UBT папки (`Binaries`, `Intermediate`, `Saved`, `DerivedDataCache`) и сгенерированные файлы решения, а также показывает движок, на который указывает `EngineAssociation`. Сгенерированный Unreal файл `.sln` больше не создаёт конфигурации запуска .NET.
- **Запуск и отладка Unreal.** Три конфигурации запуска — **Unreal Editor**, **Unreal Game** (`-game`) и **Unreal Server** (`-server`) — запускают зарегистрированный `UnrealEditor.exe` с проектом и отлаживаются через `lldb-dap`.
- **clangd понимает UEC++.** При открытии Unreal-проекта OpenIDEA в фоне запускает режим `GenerateClangDatabase` UnrealBuildTool, записывает `compile_commands.json` в кеш сборки проекта и передаёт его clangd (`--compile-commands-dir`). Автодополнение, навигация, диагностика и рефакторинги получают реальные пути к заголовкам движка, сгенерированные UHT заголовки и макросы цели. База обновляется при изменении исходников или сгенерированных UHT заголовков; ваша собственная база `compile_commands.json` или `.clangd` всегда имеет приоритет.
- **clangd и lldb-dap встроены.** Версия UE поставляется со встроенными clangd и lldb-dap, поэтому анализ C/C++ и нативная отладка работают без установки чего-либо.

Подробности — в [документации Unreal Engine](docs/en/languages/unreal.mdx), полный сайт документации (английский и упрощённый китайский) — в папке [docs/](docs/en/introduction.mdx).

## Исходный проект

OpenIDEA UE основан на открытом проекте [l0ng-ai/openidea](https://github.com/l0ng-ai/openidea) — IDE, вдохновлённой IntelliJ IDEA и распространяемой под лицензией Apache 2.0. Этот репозиторий — форк: ядро IDE, поддержка языков и экосистема плагинов взяты из исходного проекта; этот форк добавляет поддержку Unreal Engine и оптимизации.

## Сборка из исходников

OpenIDEA — приложение на Tauri 2: Rust-бэкенд (`crates/`, `src-tauri/`) и внешний интерфейс на React + TypeScript (`src/`). Нужны обе цепочки инструментов (Rust ≥ 1.96, Node 22.22.2+, pnpm 11, системные зависимости Tauri).

```bash
git clone https://github.com/lijiupeng/openidea-ue.git
cd openidea-ue
pnpm install
pnpm tauri dev
```

Требования, проверки и типичные подводные камни — на странице [Настройка разработки](docs/en/contribute/setup.mdx).

## Возможности, унаследованные от OpenIDEA

- Редактор, анализ кода, отладчик, Git, терминал, клиенты баз данных и HTTP для более чем 60 языков; сборки для macOS, Windows и Linux.
- Привычный способ работы в IntelliJ IDEA: сочетания клавиш, окна инструментов, глобальный поиск, быстрые исправления `Alt+Enter`.
- Плагины WebAssembly в изолированной среде: действия, автодополнение, быстрые исправления, окна инструментов, пользовательские редакторы, темы, значки файлов и языки.
- AI-агенты для кодирования в окне инструментов и инструменты самой IDE через встроенный MCP-сервер.
- Удалённая разработка по SSH или в dev-контейнерах через `openidea-server`.

## Сравнение производительности

Открытие проекта [freqtrade](https://github.com/freqtrade/freqtrade) (Python, около 770 файлов)
с прогретыми кешами, медиана пяти запусков (измерение исходного OpenIDEA):

|                                                | OpenIDEA            | IntelliJ IDEA 2026.2.3 |
| ---------------------------------------------- | ------------------- | ---------------------- |
| Появление окна с проектом                      | **0,9 с**           | 3,1 с                  |
| Готовность (нагрузка на CPU стабилизировалась) | **1,1 с**           | 13,2 с                 |
| Память (USS, все процессы)                     | **169 МБ**          | 2011 МБ                |
| Процессорное время до готовности               | **2,4 с**           | 47,9 с                 |
| Загрузка CPU в простое                         | **4 %** одного ядра | 7 % одного ядра        |
| Завершение работы                              | **0,3 с**           | 5,9 с                  |

Использовались релизная сборка OpenIDEA из ветки `main` исходного проекта и IDEA с настройками и плагинами по умолчанию.
Окружение: Windows 11, 32-ядерный процессор AMD, 62 ГБ оперативной памяти.
IDEA глубже анализирует Python-код, поэтому к моменту готовности обе IDE выполняют разный объём работы.
Измерения обеих IDE проводились извне по одной методике: с помощью
[`perf/compare`](perf/compare) можно повторить тест на своём компьютере со своими проектами.

## Участие в разработке

Правила проекта, соглашения о коде и проверки — в [CONTRIBUTING.md](CONTRIBUTING.md) и [AGENTS.md](AGENTS.md). Задачи и pull request'ы для этого форка отправляйте на [lijiupeng/openidea-ue](https://github.com/lijiupeng/openidea-ue/issues).

## Лицензия

[Apache 2.0](LICENSE). Включённые в поставку сторонние ресурсы перечислены в [`THIRD_PARTY_LICENSES.md`](THIRD_PARTY_LICENSES.md).

<sub>OpenIDEA не связан с JetBrains. IntelliJ IDEA — товарный знак JetBrains s.r.o. OpenIDEA UE — форк l0ng-ai/openidea, не связанный с исходным проектом OpenIDEA.</sub>
