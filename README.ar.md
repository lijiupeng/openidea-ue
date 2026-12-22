<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="src-tauri/icons/source/openidea-wordmark-dark.svg">
    <img src="src-tauri/icons/source/openidea-wordmark.svg" alt="OpenIDEA" height="56">
  </picture>
</p>

<p align="center" dir="rtl">
  OpenIDEA UE — إصدار OpenIDEA الخاص بمحرك Unreal Engine.
</p>

<p align="center">
  <a href="README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.tr.md">Türkçe</a> · <a href="README.ru.md">Русский</a> · <a href="README.ja.md">日本語</a> · العربية
</p>

<p align="center" dir="rtl">
  <a href="https://github.com/lijiupeng/openidea-ue/releases/latest"><b>التنزيل</b></a>
  &nbsp;·&nbsp;
  <a href="docs/en/languages/unreal.mdx">توثيق Unreal Engine</a>
  &nbsp;·&nbsp;
  <a href="#ميزات-ue">ميزات UE</a>
  &nbsp;·&nbsp;
  <a href="#البناء-من-المصدر">البناء من المصدر</a>
  &nbsp;·&nbsp;
  <a href="#المشروع-الأصلي">المشروع الأصلي</a>
</p>

<div dir="rtl">

## OpenIDEA UE

OpenIDEA UE هو fork من مشروع [OpenIDEA](https://github.com/l0ng-ai/openidea) مفتوح المصدر، أُعدَّ ليكون **إصدارًا خاصًا بمحرك Unreal Engine**: يحتفظ بكل ما يقدّمه OpenIDEA (اختصارات لوحة مفاتيح IntelliJ IDEA ونوافذ الأدوات، وأكثر من 60 لغة، ومصحح أخطاء، وGit، وطرفية، وعميل قواعد بيانات وآخر لـ HTTP)، ويضيف إصلاحات وتحسينات خاصة بالعمل على مشاريع Unreal Engine (UEC++):

- **مشاريع Unreal نوع مشروع من الدرجة الأولى.** المجلد الذي يحتوي في مستواه الأعلى على ملف `.uproject` يُكتشف كمشروع Unreal Engine. تنتقل نافذة أدوات المشروع إلى لوحة **Unreal** التي تخفي المجلدات التي يولّدها UBT (`Binaries` و`Intermediate` و`Saved` و`DerivedDataCache`) وملفات الحل المولّدة، وتعرض المحرك الذي يحلّه `EngineAssociation`. ولم يعد ملف `.sln` الذي يولّده Unreal يُنشئ إعدادات تشغيل لـ .NET.
- **تشغيل Unreal وتصحيح أخطائه.** ثلاثة إعدادات تشغيل — **Unreal Editor** و**Unreal Game** (`-game`) و**Unreal Server** (`-server`) — تشغّل `UnrealEditor.exe` المسجّل مع المشروع، وتُصحَّح أخطاؤها عبر `lldb-dap`.
- **clangd يفهم UEC++.** عند فتح مشروع Unreal يشغّل OpenIDEA في الخلفية وضع `GenerateClangDatabase` في UnrealBuildTool، ويكتب `compile_commands.json` في ذاكرة البناء المؤقتة للمشروع، ويوجّه clangd إليه (`--compile-commands-dir`). وهكذا تستفيد الإكمالات والتنقّل والتشخيصات وإعادة الهيكلة من مسارات تضمين المحرك الفعلية وترويسات UHT المولّدة وماكروهات الهدف. تُحدَّث قاعدة البيانات عند تغيّر الملفات المصدرية أو ترويسات UHT المولّدة، وتفوز دائمًا قاعدة `compile_commands.json` أو `.clangd` التي توفّرها أنت.
- **clangd وlldb-dap مضمّنان.** يأتي إصدار UE مع clangd وlldb-dap مضمّنين، لذا يعمل تحليل شيفرة C/C++ والتصحيح الأصلي دون تثبيت أي شيء.

للتفاصيل راجع [توثيق Unreal Engine](docs/en/languages/unreal.mdx)، وللموقع التوثيقي الكامل (بالإنجليزية والصينية المبسّطة) راجع مجلد [docs/](docs/en/introduction.mdx).

## المشروع الأصلي

يستند OpenIDEA UE إلى [l0ng-ai/openidea](https://github.com/l0ng-ai/openidea)، بيئة التطوير مفتوحة المصدر المستوحاة من IntelliJ IDEA والمرخّصة بموجب Apache 2.0. هذا المستودع fork: نواة IDE ودعم اللغات ومنظومة الإضافات تأتي من المشروع الأصلي، وهذا الـ fork يضيف دعم Unreal Engine والتحسينات الخاصة به.

## البناء من المصدر

OpenIDEA تطبيق Tauri 2: خلفية بـ Rust (`crates/` و`src-tauri/`) وواجهة أمامية بـ React + TypeScript (`src/`). تحتاج إلى سلسلتي الأدوات (Rust ‏1.96 فأحدث، وNode 22.22.2 فأحدث، وpnpm 11، وتبعيات Tauri النظامية).

```bash
git clone https://github.com/lijiupeng/openidea-ue.git
cd openidea-ue
pnpm install
pnpm tauri dev
```

راجع [بيئة التطوير](docs/en/contribute/setup.mdx) للمتطلبات والفحوصات والمزالق الشائعة.

## ميزات موروثة من OpenIDEA

- محرر وتحليل شيفرة ومصحح أخطاء وGit وطرفية وعميل قواعد بيانات وعميل HTTP لأكثر من 60 لغة؛ ونسخ لأنظمة macOS وWindows وLinux.
- أسلوب العمل في IntelliJ IDEA: اختصارات لوحة المفاتيح ونوافذ الأدوات والبحث في كل شيء وإصلاحات `Alt+Enter` السريعة.
- إضافات WebAssembly معزولة: إجراءات وإكمال وإصلاحات سريعة ونوافذ أدوات ومحررات مخصصة وسمات وأيقونات ملفات ولغات.
- وكلاء برمجة بالذكاء الاصطناعي في نافذة أدوات، مع أدوات IDE نفسها عبر خادم MCP المضمّن.
- تطوير عن بُعد عبر SSH أو في حاويات تطوير عبر `openidea-server`.

## قياس الأداء

فتح مشروع [freqtrade](https://github.com/freqtrade/freqtrade) (بلغة Python، نحو 770 ملفًا)
مع ذاكرة تخزين مؤقت جاهزة (warm caches)، ووسيط 5 مرات تشغيل (قياس مشروع OpenIDEA الأصلي):

|                              | OpenIDEA              | IntelliJ IDEA 2026.2.3 |
| ---------------------------- | --------------------- | ---------------------- |
| ظهور النافذة مع المشروع      | **0.9 s**             | 3.1 s                  |
| الجاهزية (استقرار المعالج)   | **1.1 s**             | 13.2 s                 |
| الذاكرة (USS، لكل العمليات)  | **169 MB**            | 2011 MB                |
| وقت المعالج حتى الجاهزية     | **2.4 s**             | 47.9 s                 |
| استهلاك المعالج في وضع الخمول | **4 %** من نواة واحدة | 7 % من نواة واحدة      |
| الإغلاق                        | **0.3 s**             | 5.9 s                  |

بناء إصدار (release build) من OpenIDEA من الفرع `main` للمشروع الأصلي، وIDEA بالإعدادات والإضافات الافتراضية، على
Windows 11، بمعالج AMD من 32 نواة، وذاكرة RAM بسعة 62 GB.
يحلّل IDEA شيفرة Python بعمق أكبر، لذا لا تعني "الجاهزية" القدر نفسه من العمل لدى
الطرفين. يُقاس كلاهما من الخارج بالطريقة نفسها: راجع
[`perf/compare`](perf/compare) لتشغيل القياس على جهازك ومشاريعك.

## المساهمة

راجع [CONTRIBUTING.md](CONTRIBUTING.md) و[AGENTS.md](AGENTS.md) لقواعد المشروع وأعراف الكود والفحوصات. تُرسل المشكلات وطلبات السحب الخاصة بهذا الـ fork إلى [lijiupeng/openidea-ue](https://github.com/lijiupeng/openidea-ue/issues).

## الترخيص

[Apache 2.0](LICENSE). الأصول المضمّنة من أطراف ثالثة مذكورة في [`THIRD_PARTY_LICENSES.md`](THIRD_PARTY_LICENSES.md).

<sub>لا يرتبط المشروع بشركة JetBrains. IntelliJ IDEA علامة تجارية لشركة JetBrains s.r.o. OpenIDEA UE هو fork من l0ng-ai/openidea ولا يرتبط بالمشروع الأصلي OpenIDEA.</sub>

</div>
