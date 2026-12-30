This is a mobile app in Rust, made with [Uxide](https://github.com/k18k/uxide) for Android and iOS. `PRODUCT.md` says what it is for; the interface is in English and Polish.

## Uxide is new: do not guess its API

It is not React, Leptos or Dioxus. Before writing UI code, read the skill for the version in `Cargo.toml`: https://raw.githubusercontent.com/k18k/uxide/v0.8.0/skills/uxide/SKILL.md. A component runs once; only properties that read a signal change later.

## Commands

```bash
cargo test                                   # calculations and whole screens, no device needed
cargo clippy --all-targets -- -D warnings
cargo fmt
uxide check                                  # compiles the Rust code for iOS and Android
uxide run ios --device <simulator>           # README.md says how to install `uxide`
```

Run the first three before calling a task done, and `uxide build ios` and `uxide build android` after changing Swift or Kotlin. For Android always name an emulator, `uxide run android --device emulator-5554`: a connected phone may be the owner's, with real data.

## Where things go

- `src/domain` calculates and knows nothing of the UI. Money is in grosze, volume in millilitres, distance in metres, all integers.
- Charts are drawn on a `Canvas` (`src/ui/chart.rs`); only the rolling number is a native view, in `ios/Drawings.swift` and `android/pl/zwrotlpg/app`. `src/ui/device.rs` is the native module for the lock and for less motion.
- `src/ui` holds the building blocks, `src/screens` one file for each screen. `src/screens/tests.rs` runs the app with real SQLite.
- `target/uxide/` is generated. Change `uxide.toml` instead.

## Rules

- Every text people see is in `texts/en.toml` and `texts/pl.toml` and is shown with `t!`; numbers and dates go through `src/domain/format.rs`. What reads or writes them in a test needs a phone with a language: `phone("pl-PL")` in `src/domain/tests.rs`.
- No real data of anybody in examples, tests or pictures.
- Owners have years of entries. Never change the app id, the name or the place of the database, its tables or the setting names without a migration, and keep `docs/CSV_FORMAT.md` true.
- Save first, then show: the screen only shows what is in the database.
- The fields of `LpgFill` and `PetrolPurchase` are the columns of their tables, under the same names and in the same order. Renaming one needs a migration.
- `backup_dir_uri` holds the address of a `UserFolder`. It and `locks` are of this phone only and are never taken from a file.
- The app promises that nothing leaves the phone (`docs/PRIVACY.md`, the stores). It has no permission for the network; keep it so.
- Movement is short and stops for people who want less of it: `animate` and `appear` see to that, `glide` asks the phone.
- After a change of the dependencies run `python3 scripts/licenses.py`.

Known gaps of Uxide are in [its issues](https://github.com/k18k/uxide/issues).
