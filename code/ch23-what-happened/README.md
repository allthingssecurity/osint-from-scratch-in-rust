# Chapter 23: what happened, and when?

Find out how many of 45 news pages are copies, and put them in order. No crates are needed, and nothing here needs the internet. Each program takes less than a second.

```
cargo run -q --bin pair
cargo run -q --bin groups
cargo run -q --bin limits
cargo run -q --bin times
cargo test
```

1. `pair` compares the first headline with two others: 90 percent and 50 percent of the words are the same.
2. `groups` puts headlines with at least 75 percent on one pile. There are 18 piles, and the four biggest have 8, 8, 7 and 5 pages.
3. `limits` does it with other limits. From 70 to 100 percent there are 17 to 20 piles.
4. `times` prints a 5 for each headline with 7.5, a 4 for each one with 7.4, and a `-` for the others, sorted by time.

What the programs printed for the book is in the folder `results`. `lines.txt` has the lines that the chapter quotes from the data.

## data/news.txt

45 lines: the time when GDELT saw the page (world time, 30 November 2026), the site, the headline.

- **Source:** The GDELT Project, https://www.gdeltproject.org/, asked on 23 December 2026. The project lets everybody use its data if they name it and link to it.
- **What we left out:** the answer had 96 pages. 43 are in other languages, 4 are only lists of other pages, and 4 are about other earthquakes. We also left out the addresses of the pages. We never look at who wrote them.
- **What we changed:** GDELT puts spaces around each full stop and comma. We made "7 . 4" into "7.4", took out commas and the like, and cut off the name of the site at the end of a headline.

## data/quake.txt

A few lines about the earthquake, written by our script from the page us6000uee5 of the USGS (https://earthquake.usgs.gov/earthquakes/eventpage/us6000uee5), downloaded on 23 December 2026.
Data of the USGS are in the public domain, so everybody may use them.

The script that made both files is `make-ch23-data.py` in `code/tools`. You don't need it to run the programs.
