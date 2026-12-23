# Chapter 11: the shadow clock

Find out at what time a picture was taken, from the shadow of a street lamp. The lamp is 4 metres high, and its shadow is 5.4 metres long. (Both numbers belong to the story.)

```
cargo run -q --bin known
cargo run -q --bin day
cargo run -q --bin clock
cargo run -q --bin claim
cargo test
```

1. `known` tests the two tools with answers that we know: 1.00, 1.35, 90.0, 60.0 and 0.0.
2. `day` prints the sun and the shadow for every hour of 14 August 2024.
3. `clock` finds the times when the shadow is near 5.4 metres: 08:45 and 16:05.
4. `claim` prints the shadow on 23 December 2026 at 08:10. It's 11.50 metres long and falls to the west.

**Try it with your own stick.** Change `NORTH`, `EAST` and `LAMP` in `src/lib.rs` to your spot and your stick. The number 82.5 is for Indian clocks. Other countries use another line, and in some of
them the clocks change in summer. **Never look at the sun.** You only need the shadow.

For another day you need two numbers: how far north the sun's spot is, and by how many minutes the sun is late. The chapter has a small table. The script
`code/tools/check-ch11-sun.py` works them out for any day, with the formulas of the solar calculator of NOAA, an American weather and ocean agency. It also shows how far our simple program is off.

What the programs printed for the book is in the folder `results`. Nothing here needs the internet, and there are no data files.
