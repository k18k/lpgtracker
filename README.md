# Zwrot LPG

Aplikacja, która liczy, ile naprawdę oszczędza instalacja LPG w samochodzie i kiedy się zwróci.
Działa bez internetu i bez konta, a dane zostają w telefonie. Co i dlaczego: [PRODUCT.md](PRODUCT.md).

Napisana w Ruście z [Uxide](https://github.com/k18k/uxide), z natywnymi widokami na iOS i Androidzie.

## Uruchomienie

Potrzebny jest [Rust](https://rustup.rs), a do tego Xcode (iOS) albo Android Studio z NDK i Java 17 (Android).
Uxide nie ma jeszcze w crates.io, więc jego narzędzie instaluje się z GitHuba, w tej samej wersji co w [Cargo.toml](Cargo.toml):

```bash
cargo install --git https://github.com/k18k/uxide --rev b28984c25be81a31b9740ef93b8b5e64201055b8 uxide-cli
rustup target add aarch64-apple-ios-sim aarch64-apple-ios
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
```

| Polecenie | Co robi |
|---|---|
| `cargo test` | Testy obliczeń i całych ekranów, bez telefonu |
| `uxide run ios` | Uruchamia w symulatorze (`--device <nazwa>` wybiera który) |
| `uxide run android` | Uruchamia na podłączonym telefonie albo w emulatorze |
| `uxide build android` | Buduje niepodpisany plik APK |

## Gdzie co jest

| Miejsce | Zawartość |
|---|---|
| [src/domain](src/domain) | Obliczenia: pomiary od pełna do pełna, prognoza, statystyki, CSV |
| [src/data](src/data) | Baza, kopie zapasowe i stan wspólny dla ekranów |
| [src/ui](src/ui), [src/screens](src/screens) | Wygląd i ekrany |
| [ios](ios), [android](android) | To, czego Uxide jeszcze nie ma: SQLite, okna systemowe, pliki, wykresy |
| [uxide.toml](uxide.toml) | Nazwa, identyfikator, ikona, fonty |
| [docs/CSV_FORMAT.md](docs/CSV_FORMAT.md) | Format eksportu i kopii zapasowej |

Projekty Xcode i Gradle powstają same w `target/uxide/`; nie ma sensu ich edytować.

## Wydania

Każda zmiana na `main` buduje podpisany plik APK i publikuje go w GitHub Releases ([android.yml](.github/workflows/android.yml)).
Nowa wersja instaluje się na poprzednią i zachowuje dane, także te z pierwszej wersji aplikacji, zrobionej w Expo.

Fonty Barlow i Barlow Condensed są na licencji [OFL](assets/fonts/LICENSE.txt).
