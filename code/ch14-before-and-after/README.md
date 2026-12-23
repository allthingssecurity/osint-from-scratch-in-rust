# Chapter 14: before and after

Compare two satellite pictures of Bellandur Lake in Bangalore, and count what changed. No crates are needed, and nothing here needs the internet.

```
cargo run -q --bin look
cargo run -q --bin count
cargo run -q --bin town
cargo run -q --bin mark
cargo test
```

1. `look` shows the colours of three spots on both days, and the letter that they get: D (dark), G (green) or B (bare or dry).
2. `count` counts these letters inside the lake. Bare or dry dots go from 64 of 100 in February to 15 of 100 in November.
3. `town` prints the change of 36 squares full of houses, where little should change. The biggest change is 25 of 64 dots.
4. `mark` saves `photos/marked.bmp`. Squares in the lake that are much less bare than before are red. The program also counts the squares outside the lake.

What the programs printed for the book is in the folder `results`.

## The pictures

All pictures are 408 x 200 dots, and one dot is 10 metres on the ground. These are true pictures, not drawings.

- `before.bmp`: 11 February 2026. `after.bmp`: 23 November 2026. Both were taken by the Sentinel-2 satellites. We cut out the same piece of both and changed no colours.
  Credit: **Contains modified Copernicus Sentinel data 2026.** Anybody may use this data, with this credit.
- `lake.bmp`: white where the map says "Bellandur Lake", black elsewhere. Credit: **© OpenStreetMap contributors, Overture Maps Foundation** (Overture Maps, 2026-12-16).
  This file is made from OpenStreetMap data, so it is shared under the same licence, the Open Database License (ODbL): https://opendatacommons.org/licenses/odbl/
- The message in the chapter belongs to the story. The colours can't tell why something changed.

The script that cut the pictures is `code/tools/make-ch14-pictures.py`. You don't need it to run the programs.
