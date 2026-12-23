# Chapter 19: seen before, again

Find out if a video is a piece of an old video. No crates are needed, and nothing here needs the internet. Every program takes less than a second.

```
cargo run -q --bin draw
cargo run -q --bin hand
cargo run -q --bin search
cargo run -q --bin wrong
cargo run -q --bin harder
cargo run -q --bin turn
cargo run -q --bin still
cargo test
```

1. `draw` prints the 64 answers of picture 9 of the message, `#` for yes and `.` for no.
2. `hand` slides the two tiny pictures from the book along the five old ones. The best place is 2, with a miss of 0.5.
3. `search` slides the message along the four videos of the box. Number 3 wins: miss 0.0, at 3.0 seconds.
4. `wrong` compares videos that can't match. The smallest miss is 5.9, and so we took 3 as the limit.
5. `harder` tries three changed copies. Only `paler` stays below the limit.
6. `turn` turns the pictures of `mirrored` round, saves `videos/turned.grey`, and finds the place again: miss 0.1.
7. `still` counts how many of the 41 places fit. For the message it's 5. For a video in which nothing moves it's all 41.

What the programs printed for the book is in the folder `results`.

## The videos

Nobody filmed them. Scripts calculated them. All files are plain grey pictures without notes: 80 x 45 dots, one byte a dot, the top row first, 5 pictures a second. Picture n starts at place n x 3600.

| File | What it is |
|---|---|
| `message.grey` | every fifth picture of the message from chapter 18, 50 pictures |
| `box-1.grey` | Evening traffic, October 2026, 90 pictures like the other three of the box |
| `box-2.grey` | Fireworks, 1 January 2026 |
| `box-3.grey` | Lake festival, November 2026. The message is seconds 3 to 13 of it |
| `box-4.grey` | Full moon over the lake, September 2026. Nothing moves |
| `paler.grey`, `strip.grey`, `mirrored.grey` | the message, changed |
| `still.grey` | seconds 5 to 15 of `box-4` |

The scripts are `code/tools/make-ch18-videos.py` and `code/tools/make-ch19-videos.py`. You don't need them to run the programs.
