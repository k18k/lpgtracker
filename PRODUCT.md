# Product

## Platform

Android first, in Google Play. iOS from the same code, for the App Store.

## Stack

Rust with [Uxide](https://github.com/k18k/uxide): native views, no web view and no JavaScript. Only the rolling number and the lock are written in Swift (`ios/`) and Kotlin (`android/`). A version with accounts and a server of one's own waits on the branch `feature/fullstack`. Since version 3 the app has an id of its own, `pl.zwrotlpg.lpgtracker3`; the history of versions 1.x comes over as a CSV file.

## Users

Owners of a car with an aftermarket LPG installation, in Poland, who want to know whether it pays off. One car, used at every refuel for years. The first of them drives a Mini Cooper R50 with an installation for 4300 zł.

## Product Purpose

Show, honestly and precisely, how much money the LPG installation actually saves, how much of its cost has been recovered, and how much money and distance remain to break even. Success: the owner logs every refuel in seconds and trusts the numbers enough to stop keeping them anywhere else.

## Positioning

Not a generic fuel log. The whole product is built around one cash model: hypothetical petrol cost of every full-to-full LPG interval (reference petrol consumption × that day's petrol price) minus what was actually paid for LPG and for every litre of petrol bought, measured against the installation cost. Numbers are deterministic, reproducible after import, and never invent data for incomplete intervals.

## Operating Context

- Ritual: fill LPG to full → reset trip meter → drive → fill to full again → enter trip distance and litres → reset trip again.
- Entries are made at the pump right after fuelling (one hand, outdoors, sunlight or night) or seated in the car with the receipt and trip meter in front of them.
- Petrol is bought occasionally (cold start, warm-up); only money and litres are recorded, never distance.
- Data moves between phones only through a CSV file the owner exports and imports.

## Capabilities and Constraints

- Fully offline: no backend, accounts, ads or analytics, and on Android no permission for the network.
- An optional lock opens the app with a face, a finger or the code of the phone.
- Nothing about the car is guessed: name, cost and reference consumption are typed in the introduction.
- Polish UI, PLN, litres, kilometres, Polish number formatting (decimal comma).
- Money computed in integer units (grosze) with no cumulative rounding drift; consumption averages are weighted (total litres / total distance).
- Cash model: petrol purchases are deducted on their purchase date; LPG intervals are attributed to the date of the closing full fill.
- First fill that starts measurement, partial fills, and gaps never produce a fake consumption interval.
- Configurable: car name, installation cost, installation date, reference petrol consumption, LPG tank capacity and how full it gets (80%), default fuel prices. Changing the reference consumption recalculates history; historical prices stay with their entries.
- Data must stay recoverable even if the app crashes or has a critical bug: no encryption of the data (plain SQLite, plain CSV), and an automatic plain-text CSV backup written after every change to a user-chosen folder outside the app sandbox, readable by a human or an AI without the app.
- Versioned, documented CSV export/import (settings + all entries, stable IDs, full precision, unambiguous dates), with preview, validation, duplicate detection, merge or replace, transactional apply.

## Brand Commitments

"Zwrot LPG". British racing green with racing yellow, after the car. The dial that shows the payback is also the icon.

## Evidence on Hand

Reference test case from the owner: 450 km, 40 l LPG at 3.50 zł/l, petrol 6.69 zł/l, reference 8.3 l/100 km → LPG cost 140 zł, 8.89 l/100 km, 31.11 zł/100 km, hypothetical petrol 249.87 zł, saving 109.87 zł; with 30 zł of petrol bought, net 79.87 zł. No other real data exists yet; demo data must never be shown as the owner's history.

## Product Principles

1. The saved-money figure is the hero, and it is always honest: negative results are shown, never hidden or clamped.
2. Logging a refuel takes seconds; nothing decorative may slow it down.
3. Every number can be explained: the app shows how it was computed.
4. No fake data: incomplete intervals, petrol distance, and forecasts with little data are labelled, not guessed.
5. The owner's data is theirs: always exportable, restorable, and never overwritten without confirmation.

## Accessibility & Inclusion

Screen-reader labels on all controls and figures, readable at large system font sizes, honours the system reduce-motion setting, high contrast for outdoor use.
