# Format eksportu `lpgtracker-csv`, wersja 1

Jeden plik CSV zawiera całą bazę: ustawienia, tankowania LPG i zakupy benzyny.
Wystarcza do pełnego odtworzenia aplikacji na innym telefonie. Da się go też czytać
bez aplikacji: w arkuszu, edytorze tekstu albo przez asystenta AI.

Ten sam format ma automatyczna kopia `lpgtracker-kopia.csv`, którą aplikacja zapisuje
po każdej zmianie (wewnątrz aplikacji i, jeśli wskazano, w wybranym folderze telefonu).

## Kodowanie i składnia

- UTF-8 z BOM (polskie znaki poprawnie w Excelu).
- Separator pól: przecinek. Wiersze: CRLF. Cytowanie wg RFC 4180: pole z przecinkiem,
  średnikiem, cudzysłowem lub nową linią jest w `"..."`, a cudzysłów w środku podwaja się (`""`).
- Liczby w eksporcie: kropka dziesiętna, bez separatorów tysięcy, pełna zapisana precyzja.
- Daty: ISO 8601 z przesunięciem strefy, np. `2026-10-21T14:32:00.000+02:00`.
- Importer przyjmuje też: separator `;`, przecinek dziesiętny (`3,49`), daty bez strefy
  (czas lokalny), wartości logiczne `true/false`, `1/0`, `tak/nie`.

## Kolumny

Każdy wiersz ma te same kolumny, a o znaczeniu wiersza decyduje `record`.

| kolumna | `lpg` | `petrol` | `setting` / `meta` |
|---|---|---|---|
| `record` | `lpg` | `petrol` | `setting` lub `meta` |
| `id` | stały identyfikator wpisu | stały identyfikator wpisu | puste |
| `datetime` | data i godzina tankowania | data zakupu | |
| `amount_pln` | zapłacona kwota, zł (2 miejsca) | kwota zakupu, zł | |
| `litres` | zatankowane litry LPG (3 miejsca) | litry (opcjonalnie) | |
| `price_pln_per_l` | cena LPG zł/l (3 miejsca) | cena zł/l (opcjonalnie) | |
| `trip_km` | dystans z licznika od poprzedniego wpisu LPG, km (3 miejsca); puste = nieznany | | |
| `full_tank` | `true` = do pełna | | |
| `restart` | `true` = pomiar od nowa (odcinek kończący się tu nie jest liczony) | | |
| `petrol_price_pln_per_l` | cena benzyny w dniu tankowania (do porównania) | | |
| `odometer_km` | przebieg całkowity (opcjonalnie) | | |
| `note` | notatka | notatka | |
| `created_at`, `updated_at` | czas utworzenia i ostatniej edycji wpisu | jw. | |
| `key`, `value` | | | nazwa i wartość |

Wpis LPG z `litres = 0`, `amount_pln = 0` i `full_tank = true` to znacznik
„start ewidencji z pełnym zbiornikiem”.

### Wiersze `meta`

`format` = `lpgtracker-csv`, `version` = `1`, `exported_at`, `units`.

### Wiersze `setting`

| key | znaczenie |
|---|---|
| `car_name` | nazwa samochodu |
| `install_cost_pln` | koszt instalacji LPG |
| `install_date` | data montażu (puste = nieznana) |
| `ref_consumption_l_per_100km` | spalanie benzyny będące punktem odniesienia |
| `tank_capacity_l`, `tank_fill_pct` | zbiornik LPG i dopuszczalne napełnienie w % |
| `last_lpg_price_pln_per_l`, `last_petrol_price_pln_per_l` | ostatnio używane ceny |
| `recent_window` | liczba ostatnich pomiarów w prognozie „ostatnie” |
| `theme` | `system` / `light` / `dark` |
| `dashboard_hidden` | ukryte sekcje pulpitu, rozdzielone `|` |

## Jak z tych danych liczyć wyniki

1. Posortuj wpisy LPG po `datetime`.
2. Pierwszy wpis z `full_tank = true` rozpoczyna pomiar (nie jest odcinkiem).
3. Kolejne wpisy sumują `trip_km`, `litres` i `amount_pln`, aż do następnego pełnego
   tankowania, które zamyka odcinek. Odcinek jest pomijany, gdy zamyka go `restart = true`
   albo w którymś wpisie brakuje `trip_km`. Wtedy to pełne tankowanie zaczyna nowy pomiar.
4. Dla odcinka: spalanie = litry ÷ km × 100; benzyna hipotetycznie = Σ (`trip_km` ÷ 100 ×
   spalanie odniesienia × `petrol_price_pln_per_l` danego wpisu); oszczędność = benzyna − LPG.
5. Oszczędność łączna = Σ oszczędności odcinków − Σ wszystkich zakupów benzyny (model kasowy).
6. Zwrot = oszczędność łączna ÷ koszt instalacji. Pozostało = max(0, koszt − oszczędność).

## Przykład

```csv
record,id,datetime,amount_pln,litres,price_pln_per_l,trip_km,full_tank,restart,petrol_price_pln_per_l,odometer_km,note,created_at,updated_at,key,value
meta,,,,,,,,,,,,,,format,lpgtracker-csv
meta,,,,,,,,,,,,,,version,1
setting,,,,,,,,,,,,,,install_cost_pln,4300.00
setting,,,,,,,,,,,,,,ref_consumption_l_per_100km,8.300
lpg,lpg_a1,2026-10-01T18:00:00.000+02:00,133.00,38.000,3.500,,true,false,6.690,,"Start, pełny bak",2026-10-01T18:01:00.000+02:00,2026-10-01T18:01:00.000+02:00,,
lpg,lpg_b2,2026-10-08T17:30:00.000+02:00,140.00,40.000,3.500,450.000,true,false,6.690,182345,,2026-10-08T17:31:00.000+02:00,2026-10-08T17:31:00.000+02:00,,
petrol,pb_c3,2026-10-05T08:10:00.000+02:00,30.00,,,,,,,,zimny start,2026-10-05T08:11:00.000+02:00,2026-10-05T08:11:00.000+02:00,,
```

Wynik: spalanie 8,89 l/100 km, koszt LPG 140,00 zł, benzyna hipotetycznie 249,87 zł,
oszczędność 109,87 zł, po odjęciu benzyny 79,87 zł.

## Surowa baza

Aplikacja trzyma dane w nieszyfrowanym SQLite (`lpgtracker.db`, tabele `lpg_fills`,
`petrol_purchases`, `settings`). Kwoty są w groszach, litry w mililitrach, dystans w metrach,
ceny w tysięcznych złotego, czasy w milisekundach od 1970-01-01 UTC. Ekran awaryjny
aplikacji pozwala udostępnić zarówno ten plik, jak i kopię CSV.
