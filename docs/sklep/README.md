# Wydanie w sklepach

| Plik | Do czego |
|---|---|
| [opis.md](opis.md) | Nazwa, opisy, słowa kluczowe |
| [ikona-512.png](ikona-512.png) | Ikona w Google Play |
| [grafika-1024x500.png](grafika-1024x500.png) | Grafika promocyjna w Google Play |
| [android](android) | Zrzuty ekranu do Google Play |
| [ios](ios), [ios-6.3](ios-6.3) | Zrzuty ekranu do App Store: iPhone 6,9″ i 6,3″ |
| [en/ios](en/ios), [en/ios-6.3](en/ios-6.3) | To samo po angielsku |
| [../PRIVACY.md](../PRIVACY.md) | Polityka prywatności; sklepy chcą jej adresu |

Zrzuty pokazują przykładowe dane. Grafiki robi z surowych zrzutów `swift scripts/store_pictures.swift <folder>`.

## Google Play

1. Załóż konto w [Play Console](https://play.google.com/console) i utwórz aplikację: język polski, bezpłatna.
2. Podpisywanie zostaw domyślne: Google tworzy klucz aplikacji, a klucz projektu z GitHuba służy tylko do
   wysyłania i w razie zgubienia da się go wymienić. Skutek: wersji 3.x ze sklepu i z GitHub Releases nie da się
   zainstalować jednej na drugą. Przed zmianą źródła wyeksportuj CSV.
3. Pobierz plik `.aab` z ostatniego przebiegu [Android](../../.github/workflows/android.yml) i wgraj go do testów.
   Pierwszy trzeba wgrać ręcznie.
4. Wypełnij „Zawartość aplikacji” odpowiedziami z tabeli poniżej i wklej teksty z [opis.md](opis.md).
5. Konto osobiste założone po 13 listopada 2023 wymaga
   [testu zamkniętego](https://support.google.com/googleplay/android-developer/answer/14151465): co najmniej
   12 osób przez 14 dni bez przerwy. Dopiero potem można poprosić o dostęp do produkcji.

| Pytanie | Odpowiedź |
|---|---|
| Polityka prywatności | `https://github.com/k18k/lpgtracker/blob/main/docs/PRIVACY.md` |
| Dostęp do aplikacji | Wszystko dostępne bez logowania |
| Reklamy | Nie |
| Bezpieczeństwo danych | Nie zbiera i nie udostępnia danych |
| Usługi finansowe | Aplikacja ich nie oferuje |
| Grupa docelowa | 18 lat i więcej |
| Klasyfikacja treści | Narzędzie, na wszystkie pytania „nie” |

## App Store

1. Zaloguj się w Xcode (Settings → Accounts) na konto z [Apple Developer Program](https://developer.apple.com/programs/).
   Jego `team` jest w [uxide.toml](../../uxide.toml).
2. Zarejestruj identyfikator `pl.zwrotlpg.lpgtracker3` i utwórz aplikację w App Store Connect.
3. Zbuduj i wyślij do TestFlight. Bez [store.xcconfig](../../scripts/store.xcconfig) aplikacja byłaby też na iPada:

   ```bash
   XCODE_XCCONFIG_FILE=$PWD/scripts/store.xcconfig uxide build ios --archive
   uxide submit ios
   ```

4. W „Prywatność aplikacji” wybierz „Dane nie są zbierane”.
5. Dodaj drugi język, angielski: teksty są w [opis.md](opis.md), zrzuty w [en](en), a polityka prywatności pod
   adresem `https://github.com/k18k/lpgtracker/blob/main/docs/PRIVACY.en.md`.

Przed każdym kolejnym wysłaniem do App Store zwiększ `build` w [uxide.toml](../../uxide.toml). W Androidzie robi to GitHub.
