<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="src-tauri/icons/source/openidea-wordmark-dark.svg">
    <img src="src-tauri/icons/source/openidea-wordmark.svg" alt="OpenIDEA" height="56">
  </picture>
</p>

<p align="center">
  OpenIDEA UE — OpenIDEA'nın Unreal Engine sürümü.
</p>

<p align="center">
  <a href="README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · Türkçe · <a href="README.ru.md">Русский</a> · <a href="README.ja.md">日本語</a> · <a href="README.ar.md">العربية</a>
</p>

<p align="center">
  <a href="https://github.com/lijiupeng/openidea-ue/releases/latest"><b>İndir</b></a>
  &nbsp;·&nbsp;
  <a href="docs/en/languages/unreal.mdx">Unreal Engine belgeleri</a>
  &nbsp;·&nbsp;
  <a href="#ue-ozellikleri">UE özellikleri</a>
  &nbsp;·&nbsp;
  <a href="#kaynaktan-derleme">Kaynaktan derleme</a>
  &nbsp;·&nbsp;
  <a href="#ust-proje">Üst proje</a>
</p>

## OpenIDEA UE

OpenIDEA UE, açık kaynaklı [OpenIDEA](https://github.com/l0ng-ai/openidea) projesinin bir fork'u olup **Unreal Engine sürümü** olarak düzenlenmiştir: OpenIDEA'nın tüm yeteneklerini (IntelliJ IDEA kısayolları ve araç pencereleri, 60'tan fazla dil, hata ayıklayıcı, Git, terminal, veritabanı ve HTTP istemcileri) korur ve Unreal Engine projeleri (UEC++) için özel düzeltmeler ve iyileştirmeler ekler:

- **Unreal projeleri birinci sınıf proje türü.** Üst düzeyinde `.uproject` bulunan bir klasör Unreal Engine projesi olarak algılanır. Proje aracı penceresi, UBT'nin ürettiği klasörleri (`Binaries`, `Intermediate`, `Saved`, `DerivedDataCache`) ve üretilen çözüm dosyalarını gizleyen **Unreal** paneline geçer ve projenin `EngineAssociation` değerinin çözümlediği motoru gösterir. Unreal'ın ürettiği `.sln` artık .NET çalıştırma yapılandırmalarını tetiklemez.
- **Unreal'ı çalıştırın ve hata ayıklayın.** Üç çalıştırma yapılandırması — **Unreal Editor**, **Unreal Game** (`-game`) ve **Unreal Server** (`-server`) — kayıtlı `UnrealEditor.exe`'yi projeyle başlatır ve `lldb-dap` ile hata ayıklanır.
- **clangd UEC++'yı bilir.** Bir Unreal projesi açıldığında OpenIDEA, UnrealBuildTool'un `GenerateClangDatabase` modunu arka planda çalıştırır, `compile_commands.json` dosyasını projenin derleme önbelleğine yazar ve clangd'yi ona yönlendirir (`--compile-commands-dir`). Tamamlama, gezinme, tanılamalar ve yeniden düzenlemeler böylece projenin gerçek motor başlık yollarını, UHT'nin ürettiği başlıkları ve hedef makrolarını kullanır. Kaynak dosyalar veya UHT üretimi başlıklar değiştiğinde veritabanı yenilenir; kendi `compile_commands.json` veya `.clangd` veritabanınız her zaman önceliklidir.
- **clangd ve lldb-dap yerleşik.** UE sürümü clangd ve lldb-dap ile birlikte gelir; C/C++ kod analizi ve yerel hata ayıklama ek bir kurulum gerektirmeden çalışır.

Ayrıntılar için [Unreal Engine belgelerine](docs/en/languages/unreal.mdx), tam belge sitesi (İngilizce ve Basitleştirilmiş Çince) için [docs/](docs/en/introduction.mdx) klasörüne bakın.

## Üst proje

OpenIDEA UE, IntelliJ IDEA'dan esinlenen ve Apache 2.0 lisansıyla dağıtılan açık kaynaklı [l0ng-ai/openidea](https://github.com/l0ng-ai/openidea) projesine dayanır. Bu depo bir fork'tur: IDE çekirdeği, dil desteği ve eklenti ekosistemi üst projeden gelir; bu fork Unreal Engine desteği ve iyileştirmelerini ekler.

## Kaynaktan derleme

OpenIDEA bir Tauri 2 uygulamasıdır: Rust arka ucu (`crates/`, `src-tauri/`) ve React + TypeScript ön yüzü (`src/`). İki araç zinciri de gerekir (Rust ≥ 1.96, Node 22.22.2+, pnpm 11, Tauri sistem bağımlılıkları).

```bash
git clone https://github.com/lijiupeng/openidea-ue.git
cd openidea-ue
pnpm install
pnpm tauri dev
```

Ön koşullar, kontroller ve sık karşılaşılan tuzaklar için [Geliştirme ortamı](docs/en/contribute/setup.mdx) sayfasına bakın.

## OpenIDEA'dan devralınan özellikler

- 60'tan fazla dil için editör, kod analizi, hata ayıklayıcı, Git, terminal, veritabanı ve HTTP istemcileri; macOS, Windows ve Linux sürümleri.
- IntelliJ IDEA çalışma biçimi: kısayollar, araç pencereleri, her şeyi arama, `Alt+Enter` hızlı düzeltmeleri.
- Korumalı (sandbox) WebAssembly eklentileri: eylemler, tamamlama, hızlı düzeltmeler, araç pencereleri, özel editörler, temalar, dosya simgeleri ve diller.
- Araç penceresinde AI kodlama ajanları ve yerleşik MCP sunucusu üzerinden IDE'nin kendi araçları.
- SSH veya geliştirme kapsayıcıları üzerinden uzaktan geliştirme; arka uç `openidea-server`.

## Performans karşılaştırması

[freqtrade](https://github.com/freqtrade/freqtrade) projesini (Python, ~770 dosya)
önbellekler hazırken açma, 5 çalıştırmanın ortancası (üst OpenIDEA ölçümü):

|                              | OpenIDEA                | IntelliJ IDEA 2026.2.3 |
| ---------------------------- | ----------------------- | ---------------------- |
| Projeyle pencerenin açılması | **0,9 sn**              | 3,1 sn                 |
| Hazır (CPU sakinleşti)       | **1,1 sn**              | 13,2 sn                |
| Bellek (USS, tüm işlemler)   | **169 MB**              | 2011 MB                |
| Hazır olana kadar CPU süresi | **2,4 sn**              | 47,9 sn                |
| Boştayken CPU                | Bir çekirdeğin **%4**'ü | Bir çekirdeğin %7'si   |
| Kapanma                      | **0,3 sn**              | 5,9 sn                 |

Üst projenin `main` dalından derlenmiş bir OpenIDEA sürümü ve varsayılan ayar ve eklentilerle IDEA;
Windows 11, 32 çekirdekli AMD, 62 GB RAM.
IDEA, Python'u daha derinlemesine analiz eder; yani "hazır" iki tarafta aynı işi ifade etmez.
İkisi de dışarıdan, aynı yöntemle ölçüldü: kendi makinende ve projelerinde denemek için
[`perf/compare`](perf/compare) klasörüne bak.

## Katkı

Proje kuralları, kodlama gelenekleri ve kontroller için [CONTRIBUTING.md](CONTRIBUTING.md) ve [AGENTS.md](AGENTS.md) dosyalarına bakın. Bu fork'a ait sorunlar ve pull request'ler [lijiupeng/openidea-ue](https://github.com/lijiupeng/openidea-ue/issues) adresine gönderilir.

## Lisans

[Apache 2.0](LICENSE). Dahil edilen üçüncü taraf varlıkları [`THIRD_PARTY_LICENSES.md`](THIRD_PARTY_LICENSES.md) dosyasında listelenmiştir.

<sub>JetBrains ile bağlantılı değildir. IntelliJ IDEA, JetBrains s.r.o. şirketinin ticari markasıdır. OpenIDEA UE, l0ng-ai/openidea'nın bir fork'udur ve üst OpenIDEA projesiyle bağlantılı değildir.</sub>
