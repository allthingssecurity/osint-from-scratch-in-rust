# Chapter 20: flash and bang

Find the flashes and the bangs in a video, pair them up, and work out how far away the camera was. No crates are needed, and nothing here needs the internet. Each program takes less than a second.

```
cargo run -q --bin bright
cargo run -q --bin flashes
cargo run -q --bin bangs
cargo run -q --bin gaps
cargo test
```

1. `bright` prints the average brightness of the pictures 30 to 35. It jumps from 19 to 62 in picture 33.
2. `flashes` finds four flashes, at the beats 33, 103, 155 and 248. A beat is 1/25 of a second.
3. `bangs` finds four bangs, at the beats 26, 94, 164 and 216.
4. `gaps` tries every gap from 0 to 124 beats. Only 61 fits three times, and that's 837 metres. With the rounding it's about 850.

What the programs printed for the book is in the folder `results`.

## The files

- `videos/message.grey`: 250 pictures, 25 a second, each 80 dots wide and 45 dots high. One grey byte for each dot, the top row first, no notes. It's the same file as in chapter 18.
- `videos/message.wav`: the sound of the same video. 44 bytes of notes, then 8000 numbers a second, two bytes each. Turn the volume down before you play it.

Nobody filmed this. A script calculated the show for a camera 850 metres away, and ffmpeg packed it into an MP4 file and unpacked it again.
The scripts are `make-ch18-videos.py` and `make-ch20-video.py` in `code/tools`. You don't need them to run the programs.
