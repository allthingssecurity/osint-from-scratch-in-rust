# Chapter 22: what flew over?

Find the plane behind a light in a video, and ask why ships fall silent. No crates are needed, and nothing here needs the internet. Each program takes less than a second.

```
cargo run -q --bin near
cargo run -q --bin evening
cargo run -q --bin gap
cargo test
```

`second.mp4` is the video from camera 2, with its start time in the notes. We made it with `code/tools/make-ch22-video.py`. To read the notes, take `notes.rs` of chapter 18 and change the name of the file to `../ch22-what-flew-over/second.mp4`.

1. `near` prints the planes that are in the list 5 to 10 seconds after 20:13:38. There is one, flight AXB1JC, 5.1 km away.
2. `evening` prints the closest moment of all 12 flights. Four of them came as close as 5.1 km, at four different times.
3. `gap` prints the longest gap of five ships: hours, then the speed in knots before, in and after the gap.

What the programs printed for the book is in the folder `results`. `lines.txt` has the lines that the chapter quotes from the lists.

## data/planes.txt

1462 lines: flight, time in India, degrees north, degrees east, feet. The feet are counted from about the level of the sea.

- **Source:** adsb.lol, the file for 22 November 2026 (v2026.11.22-prod-0), downloaded on 23 December 2026.
- **Licence:** the Open Database License (ODbL) 1.0. Contains information from adsb.lol, made available under the ODbL. So `planes.txt` is under the ODbL 1.0 too: https://opendatacommons.org/licenses/odbl/1-0/
- **What we left out:** we had only the first 300 MB of that day's file, so planes are missing. We kept 19:30 to 21:00, planes in the air, and spots within 60 km of the lake. We kept only flights of airlines: no private planes and no business planes. We also left out the planes' own numbers.

The lake of the story is made up. We put it at 13.145 north and 77.580 east.

## data/ships.txt

1083 lines: ship, world time, degrees north, degrees east (a minus means west), speed in knots.

- **Source:** the file AIS_2023_12_24.zip from https://marinecadastre.gov (NOAA and its partners), 24 December 2023, downloaded on 23 December 2026.
- **Licence:** CC0, so everybody may use it for everything.
- **What we left out:** all but cargo ships and tankers (23 ships), and all but a piece of sea off Florida: 26.3 to 27.7 north, 79 to 80 west. We don't accuse a ship, so there are no names.
- **The letters:** A to E are the ships that were heard north of 27.2, then not again until south of 26.7, and did more than 8.5 knots before and after. A slower ship also fell silent there. It's called `other`, like the rest.

The script that made both files is `make-ch22-data.py` in `code/tools`. You don't need it to run the programs.
