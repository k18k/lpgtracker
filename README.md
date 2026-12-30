# Zwrot LPG

Aplikacja, która liczy, ile naprawdę oszczędza instalacja LPG w samochodzie i kiedy się zwróci.
Działa bez internetu i bez konta, a dane zostają w telefonie. Jest po polsku i po angielsku, zależnie od języka telefonu. Co i dlaczego: [PRODUCT.md](PRODUCT.md).

Napisana w Ruście z [Uxide](https://github.com/k18k/uxide), z natywnymi widokami na iOS, Androidzie i Windows.

## Uruchomienie

Potrzebny jest [Rust](https://rustup.rs), a do tego Xcode (iOS) albo Android Studio z NDK i Java 17 (Android).
Narzędzie `uxide` powinno mieć tę samą wersję co biblioteka w [Cargo.toml](Cargo.toml):

```bash
cargo install --locked uxide-cli --version 0.8.0
rustup target add aarch64-apple-ios-sim aarch64-apple-ios
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
```

| Polecenie | Co robi |
|---|---|
| `cargo test` | Testy obliczeń i całych ekranów, bez telefonu |
| `uxide run ios` | Uruchamia w symulatorze (`--device <nazwa>` wybiera który) |
| `uxide run android` | Uruchamia w emulatorze albo na telefonie (`--device <numer z adb devices>` wybiera gdzie) |
| `uxide run windows` | Uruchamia w oknie na Windows 11 (wystarczy Rust) |
| `uxide build android --test-key` | Buduje wydaniowy APK do wypróbowania na telefonie |
| `python3 scripts/licenses.py` | Odświeża listę licencji po zmianie zależności |

## Gdzie co jest

| Miejsce | Zawartość |
|---|---|
| [src/domain](src/domain) | Obliczenia: pomiary od pełna do pełna, prognoza, statystyki, CSV |
| [src/data](src/data) | Baza, kopie zapasowe, raport PDF i stan wspólny dla ekranów |
| [src/ui](src/ui), [src/screens](src/screens) | Wygląd i ekrany |
| [texts](texts) | Wszystkie teksty po polsku i angielsku; brak tłumaczenia to błąd kompilacji |
| [ios](ios), [android](android) | To, czego Uxide jeszcze nie ma: tocząca się liczba i blokada kodem telefonu |
| [uxide.toml](uxide.toml) | Nazwa, identyfikator, ikona, fonty |
| [docs/sklep](docs/sklep) | Teksty, grafiki i kroki wydania w Google Play i App Store |
| [docs/PRIVACY.md](docs/PRIVACY.md), [docs/PRIVACY.en.md](docs/PRIVACY.en.md) | Polityka prywatności |
| [docs/CSV_FORMAT.md](docs/CSV_FORMAT.md) | Format eksportu i kopii zapasowej |

Projekty Xcode i Gradle powstają same w `target/uxide/`; nie ma sensu ich edytować.

## Wydania

Każda zmiana na `main` buduje podpisany plik APK i instalator `.msi` na Windows 11, a potem publikuje je w GitHub Releases ([android.yml](.github/workflows/android.yml)).
Instalator powstaje ze [scripts/windows](scripts/windows), nie wymaga uprawnień administratora i nie ma podpisu, więc Windows ostrzega przy pobranym pliku.
Pakiet `.aab` dla Google Play jest w plikach tego samego przebiegu. Kroki w sklepach: [docs/sklep](docs/sklep/README.md).
Nowa wersja instaluje się na poprzednią i zachowuje dane. Wersje 1.x mają inny identyfikator (`pl.zwrotlpg.app`),
więc są osobną aplikacją: historię przenosi się z nich eksportem i importem CSV.

Fonty Barlow i Barlow Condensed są na licencji [OFL](assets/fonts/LICENSE.txt).
