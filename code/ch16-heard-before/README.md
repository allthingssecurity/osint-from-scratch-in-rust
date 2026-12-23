# Chapter 16: heard before

Find out if a sound is a piece of an old recording. No crates are needed, and nothing here needs the internet. The longest program takes about four seconds.

```
cargo run -q --bin keep
cargo run -q --bin hand
cargo run -q --bin search
cargo run -q --bin both
cargo run -q --bin wrong
cargo run -q --bin harder
cargo run -q --bin short
cargo run -q --bin pictures
cargo test
```

1. `keep` keeps only the loudest pitch of each moment, prints a part of that row, and saves `pictures/kept.bmp`.
2. `hand` slides the short paper strip from the book along the long one. The best place is 3.
3. `search` slides the message along the six recordings of the box. Number 5 wins: 110 of 300 moments agree, at 4.0 seconds.
4. `both` saves `pictures/both.bmp`: the old recording above, the message below at its best place. Red marks agree.
5. `wrong` compares recordings that can't match. The highest count is 53, and so we took 80 as the limit.
6. `harder` tries copies with more noise, and one that is played 3 percent faster. Only `noisy` stays above the limit.
7. `short` takes only one second of the message. Then number 3 and number 5 both get 22 of 25: one whistle isn't enough.
8. `pictures` draws the six recordings as in chapter 15.

What the programs printed for the book is in the folder `results`.

## The sounds

**Turn the volume down before you listen: there are bangs.** Nobody recorded these sounds. A script calculated them, and there are no voices in them.
All have 8000 numbers a second, two bytes each. The six recordings are 20 seconds long.

| File | Label in the story |
|---|---|
| `box-1.wav` | Rain on a tin roof |
| `box-2.wav` | Train horn |
| `box-3.wav` | Fireworks, Bangalore |
| `box-4.wav` | Frogs at night |
| `box-5.wav` | Bonfire Night, London, 5 November |
| `box-6.wav` | School bell |

- `message.wav` is the same file as in chapter 15. It was cut out of `box-5.wav` at 4.02 seconds, made half as loud, and got some noise on top.
- `noisy.wav`, `very-noisy.wav` and `faster.wav` are the message, made harder to find.
- One rocket in `box-3.wav` whistles in the same way as one in `box-5.wav`. We made it so.

`pictures/paper.bmp` and `pictures/paper-long.bmp` are empty white pictures. The programs paint on copies of them.

The scripts are `code/tools/make-ch15-sounds.py` and `code/tools/make-ch15-paper.py`. You don't need them to run the programs.
