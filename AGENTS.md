This is a mobile app in Rust, made with [Uxide](https://github.com/k18k/uxide) for Android and iOS. `PRODUCT.md` says what it is for; the interface is in Polish.

## Uxide is new: do not guess its API

It is not React, Leptos or Dioxus. Before writing UI code, read the skill for the version in `Cargo.toml`: https://raw.githubusercontent.com/k18k/uxide/v0.4.1/skills/uxide/SKILL.md. A component runs once; only properties that read a signal change later.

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
- `src/data/native.rs` declares what is written in `ios/Documents.swift` and `android/modules/Documents.kt`. Change all three together. Charts are drawn on a `Canvas` (`src/ui/chart.rs`); only the rolling number is a native view, in `ios/Drawings.swift` and `android/pl/zwrotlpg/app`.
- `src/ui` holds the building blocks, `src/screens` one file for each screen. `src/screens/tests.rs` runs the app with real SQLite.
- `target/uxide/` is generated. Change `uxide.toml` instead.

## Rules

- Owners have years of entries. Never change the app id, the name or the place of the database, its tables or the setting names without a migration, and keep `docs/CSV_FORMAT.md` true.
- Save first, then show: the screen only shows what is in the database.
- The first version of the app, made with Expo, kept its database in `SQLite/` of the documents. `take_over` in `src/data/files.rs` copies it to where Uxide looks; keep that as long as somebody may update from it.

## Traps of Uxide 0.4.1

- Android deletes a database it finds damaged and goes on with an empty one. `load` in `src/data/db.rs` notices this by the CSV backup.
- `ux!` sets off `clippy::redundant_closure`, so `src/lib.rs` allows it.
- More is in [the issues](https://github.com/k18k/uxide/issues).
