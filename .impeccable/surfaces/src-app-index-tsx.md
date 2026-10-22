---
version: 1
slug: "src-app-index-tsx"
primary_target: "src/app/index.tsx"
related_targets: ["src/app"]
---

# Surface: LPG Tracker app (all screens)

Mode: Operate. Native Android (Expo Go), iOS-compatible. Code-led build.

Audience/job: one owner of a Mini Cooper R50 on LPG logs every refuel at the pump or in the car, and checks how much the 4300 zł installation has paid back. Constraints: offline, Polish, PLN, integer money, honest negative results, reduce-motion, large text.

## Direction contract

THESIS: The dashboard is the station price totem: a dark pylon of stacked lit panels whose figures are the owner's own money. Refuses the category-default grid of same-size stat cards with a blue accent.

OWN-WORLD: Pylon navy #0E1726 panels on concrete ground (light) or night asphalt (dark); white numerals; fuel-grade tabs carry real meaning: LPG amber #F5B700, PB95 nozzle green #2FA84F, loss red. Barlow Condensed for figures (tabular, tall), Barlow for UI. Hairline panel seams, 8 dp radii, no glass, no gradients.

STORY: Owner opens the app, reads "zaoszczędzone" first, then remaining money and km, sees the last refuel, taps Tankuj, logs a fill in seconds, and trusts every number because each one explains itself.

FIRST VIEWPORT: Top: car name + install cost. The pylon fills the width: hero panel "Zaoszczędziłeś" with a 64sp+ figure and a 43-cell payback track (1 cell = 100 zł, overflow cells beyond 100% in amber); below it two stacked panels "Do zwrotu" and "~ km do zwrotu" with forecast confidence; then LPG / PB95 tabs with latest prices and spend; then last refuel. Extended FAB "Tankuj" in LPG amber bottom right above the Material navigation bar (Pulpit, Historia, Statystyki, Ustawienia).

FORM: Station price totem, Impeccable's pick (rank 1 of 7 grounded), seed: seed:dbc5b7f8ad157299. Signature interaction: figures change like a totem price update, each digit rolls vertically in its fixed tabular cell; the payback track fills cell by cell. Reduce-motion: instant swap.

FINISH: unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance
