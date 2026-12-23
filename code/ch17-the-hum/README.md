# Chapter 17: the hum

Measure the hum of the electricity in a recording, and find it in the true record of the British grid. No crates are needed, and nothing here needs the internet. Each program takes about a second.

```
cargo run -q --bin hand
cargo run -q --bin hum
cargo run -q --bin whole
cargo run -q --bin parts
cargo run -q --bin wrong
cargo run -q --bin short
cargo test
```

1. `hand` slides the five numbers from the book along a record of twelve. The best place is 3.
2. `hum` prints the pitch of the hum for each 10 seconds of the recording, 35 numbers in all.
3. `whole` looks for all 35 numbers in the record. The miss is 0.0119, and that's too big.
4. `parts` looks for the first and the second part on their own. They fit at 20:08:23 and at 20:12:55, so 92 seconds are missing between them.
5. `wrong` shows the best wrong places, more than a minute away. Their misses are much bigger.
6. `short` uses fewer and fewer numbers. One minute isn't enough: it lands more than an hour too early.

What the programs printed for the book is in the folder `results`.

## The record

`evening.txt` is true data: the frequency of the British electricity grid on 5 November 2026, from 19:00:00 to 21:59:59, one value for each second. The times are GMT, the British time in November.
We cut these three hours out of the file for November 2026 and wrote only the time of day in each line. The values are unchanged.

**Supported by National Energy SO Open Data**

The licence: https://www.neso.energy/data-portal/ngeso-open-licence

NESO, the National Energy System Operator, has nothing to do with this book and doesn't recommend it.

## The sound

`sounds/long.wav` has 44 bytes of notes, and then 400 numbers a second, two bytes each, for 350 seconds. Some players can't play it. If yours can, turn the volume down first.
Nobody recorded it. A script calculated it, and there are no voices in it. Its hum follows the true record from 20:08:24 on. The noise and a few low thuds are ours.
We took out 94 seconds, after 176 seconds of the recording.

The script is `code/tools/make-ch17-hum.py`. You don't need it to run the programs. With `--test` it also does the longer tests that the chapter talks about: all 30 days, and 100 short sounds against a whole day. It needs NESO's file for the whole month.
