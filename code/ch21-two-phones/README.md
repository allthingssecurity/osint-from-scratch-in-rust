# Chapter 21: two phones, one event

Line up two videos of one show, and find the spot of the show on a map. No crates are needed, and nothing here needs the internet. Each program takes less than a second.

```
cargo run -q --bin lists
cargo run -q --bin light
cargo run -q --bin sound
cargo run -q --bin far
cargo run -q --bin place
cargo test
```

1. `lists` prints the flashes of both videos, in beats. A beat is 1/25 of a second.
2. `light` lines the videos up by their flashes: 45 beats, so 1.8 seconds.
3. `sound` does it with the bangs and gets 85 beats. That's wrong, because the bangs need more time to the camera that is further away.
4. `far` measures the second video alone: 21 beats, or 288 metres. With the rounding it's about 300.
5. `place` prints the map in small squares of 50 metres. A `1` fits camera 1, a `2` fits camera 2, and a `#` fits both. There are two patches of `#`.

What the programs printed for the book is in the folder `results`.

## The files

All four are like the ones in chapter 20: 250 grey pictures of 80 x 45 dots, and a sound with 8000 numbers a second. Turn the volume down before you play the sounds.

- `videos/message.grey` and `videos/message.wav`: the message, from camera 1.
- `videos/second.grey` and `videos/second.wav`: the video from camera 2. A small light crosses the sky between 5.0 and 7.1 seconds.

Nobody filmed this. Scripts calculated the show for a camera 850 metres away and for one 300 metres away. The map with the lake is made up too.
The script is `make-ch21-video.py` in `code/tools`. You don't need it to run the programs.
