# Chapter 15: see a sound

Turn a recording into a picture: time goes to the right, pitch goes up, and dark means loud. No crates are needed, and nothing here needs the internet.

```
cargo run -q --bin look
cargo run -q --bin loud
cargo run -q --bin known
cargo run -q --bin picture
cargo run -q --bin others
cargo test
```

1. `look` reads two notes of the WAV file and prints 8 numbers of the sound with their bytes. Some are below zero.
2. `loud` saves `pictures/loud.bmp`: how loud the message is. You see three bangs, but the whistles are only blocks.
3. `known` tests our tool on a steady tone of 1000 swings a second. It finds 10000 at 1000, and 0 at the other pitches.
4. `picture` saves `pictures/message.bmp`. Each whistle is a line that climbs, and each bang is a dark column.
5. `others` saves the same sort of picture for a steady tone, a bell and rain.

What the programs printed for the book is in the folder `results`.

## The sounds

**Turn the volume down before you listen: there are bangs.** Nobody recorded these sounds. A script calculated them, and there are no voices in them.
Each file has 44 bytes of notes, and then 8000 numbers a second, two bytes each, for 12 seconds.

- `message.wav`: three whistles, each with a bang after it, over noise and a low hum.
- `tone.wav`: a steady tone with 1000 swings a second. `bell.wav`: a bell, struck four times. `rain.wav`: rain.

`pictures/paper.bmp` is an empty white picture of 900 x 256 dots. The programs paint on a copy of it.

The scripts are `code/tools/make-ch15-sounds.py` and `code/tools/make-ch15-paper.py`. You don't need them to run the programs.
