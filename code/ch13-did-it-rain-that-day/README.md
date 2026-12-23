# Chapter 13: did it rain that day?

Look up the weather of August 2024 in Bangalore, and don't mix up "no rain" with "no number". No crates are needed, and nothing here needs the internet.

```
cargo run -q --bin day
cargo run -q --bin wrong
cargo run -q --bin count
cargo run -q --bin fits
cargo test
```

1. `day` prints the line of 14 August: no rain, and a high of 31.0 degrees.
2. `wrong` counts a missing number as 0. It finds 21 dry days, and that's wrong.
3. `count` has three answers: Y for yes, N for no, and ? for days without a number. It finds 5, 10 and 16.
4. `fits` asks if a day was dry **and** had at least 30 degrees. One day fits, ten can't be judged, and 20 are ruled out.

What the programs printed for the book is in the folder `results`. `table.txt` there is a piece of the table, not an output.

## The table

`august-2024.txt` has one line for each day: the day, the rain in millimetres, and the highest temperature in degrees Celsius. A `-` means that there is no number.

This is a true record. It comes from NOAA's Global Historical Climatology Network daily (GHCN-Daily), station IN009010100, Bangalore. We used a copy that is free for everybody (CC0).
We divided the numbers by ten, because NOAA keeps tenths, and changed nothing else. Thank you to NOAA, the National Oceanic and Atmospheric Administration of the United States. NOAA has nothing to do with this book and doesn't recommend it.

The rain of 2024 was added up from reports sent through the day. NOAA says that such numbers should be used with caution. A day in this table may not go from midnight to midnight in India.

The script `code/tools/make-ch13-table.py` made the table. You don't need it to run the programs.
