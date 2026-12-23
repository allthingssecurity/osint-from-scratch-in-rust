# Chapter 27: join the dots

Put many small answers together. No crates are needed, and nothing here needs the internet.

```
cargo run -q --bin tin
cargo run -q --bin overlap
cargo run -q --bin without
cargo run -q --bin line
cargo run -q --bin sources
cargo test
```

1. `tin` finds the latest start and the earliest end of three clues about a biscuit tin: 1530 and 1700.
2. `overlap` does it for the tree picture. Without the message, 14 August 2024 is left. With it, the clues can't all be right.
3. `without` takes the clues away, one at a time. Only without the message do the others fit.
4. `line` prints what happened, sorted by time.
5. `sources` counts the clues and the different sources for each question.

What the programs printed for the book is in the folder `results`.

## The files

- `tin.txt`, `days.txt`, `with-message.txt`: one window in each line, as name,from,to. A time is written 1530 and a day 20240814. The later one is always the bigger number. Compare them, but don't subtract them. If a side is open, there's a 0 at the start or 2400 at the end.
- `events.txt`: from,to,what happened,who says so. Day and time stand together: 202408141605.
- `clues.txt`: source,question,what the clue says.

Don't leave empty lines in these files, and end the last line with a line break. The tin is invented. The tree and its clues are the story of chapters 1 to 13.
