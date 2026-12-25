This is a mobile app in Rust, made with [Uxide](https://github.com/k18k/uxide) for Android and iOS. `PRODUCT.md` says what it is for; the interface is in Polish.

## Uxide is new: do not guess its API

It is not React, Leptos or Dioxus. Before writing UI code, read `skills/uxide/SKILL.md` in the revision that `Cargo.toml` names. Cargo keeps a checkout in `~/.cargo/git/checkouts/uxide-*`. A component runs once; only properties that read a signal change later.

## Commands

```bash
cargo test                                   # calculations and whole screens, no device needed
cargo clippy --all-targets -- -D warnings
cargo fmt
uxide check                                  # compiles the Rust code for iOS and Android
uxide run ios --device <simulator>           # README.md says how to install `uxide`
```

Run the first three before calling a task done, and `uxide build ios` and `uxide build android` after changing Swift or Kotlin. `uxide run android` installs on a connected phone if there is one: unplug it or ask first.

## Where things go

- `src/domain` calculates and knows nothing of the UI. Money is in grosze, volume in millilitres, distance in metres, all integers.
- `src/data/native.rs` declares what is written in `ios/*.swift` and `android/modules/*.kt`. Change all three together.
- `src/ui` holds the building blocks, `src/screens` one file for each screen. `src/screens/tests.rs` runs the app with real SQLite.
- `target/uxide/` is generated. Change `uxide.toml` instead.

## Rules

- Owners have years of entries. Never change the app id, the name or the place of the database, its tables or the setting names without a migration, and keep `docs/CSV_FORMAT.md` true.
- Save first, then show: the screen only shows what is in the database.

## Traps of this Uxide revision

- `grow` does nothing for a child of an `if`, `match` or `for` inside a `Row`: use plain functions for the children of a row. On iOS a `Row` in a `Row` takes the free space: use `compact` or a `View` for small ones.
- Several nodes from `{expression}` in a `match` arm lose the parent's `gap`: wrap them in a `View` with a gap.
- `ios/Taps.swift`, `ios/SwipeBack.swift` and `android/modules/NumberFields.kt` work around bugs of Uxide. Each names its issue: when you update Uxide, check whether they are still needed. More is in [the issues](https://github.com/k18k/uxide/issues).
