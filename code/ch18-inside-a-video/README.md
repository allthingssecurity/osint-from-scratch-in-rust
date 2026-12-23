# Chapter 18: inside a video

Open the boxes of an MP4 file, read its date and its length, and look at one of its pictures. No crates are needed, and nothing here needs the internet.

```
cargo run -q --bin boxes
cargo run -q --bin inside
cargo run -q --bin notes
cargo run -q --bin count
cargo run -q --bin copies
cargo run -q --bin picture
cargo test
```

1. `boxes` walks from lid to lid and prints the four outer boxes: `ftyp`, `free`, `mdat` and `moov`.
2. `inside` does the same inside `moov`: `mvhd`, two times `trak`, and `udta`.
3. `notes` reads `mvhd`: 24 December 2026, 16:10 world time, 21:40 Indian time, 10 seconds.
4. `count` goes down to the box `stsz` and finds 250 pictures.
5. `copies` reads the date of three files with the same pictures. The saved copy is 12 minutes younger, and the sent one has a 0, so it has no date.
6. `picture` paints picture 45 into `pictures/picture.bmp`. Each dot is 4 dots wide and 4 dots high.

What the programs printed for the book is in the folder `results`.

You can try your own video: put a copy into `videos`, and write its name into the program. Some long or new videos use other forms of the boxes, and then the numbers are nonsense. If a program doesn't stop, hold Ctrl and press C.

## The files

**Turn the volume down before you play the videos: there are bangs.** Nobody filmed them. A script calculated the pictures and the sound.

| File | What it is |
|---|---|
| `videos/message.mp4` | the message: 10 seconds, 25 pictures a second, 320 x 180 dots, with sound |
| `videos/message-saved.mp4` | the same, saved again 12 minutes later |
| `videos/message-sent.mp4` | the same, without a date |
| `videos/message.grey` | the 250 pictures of the message, unpacked and smaller |
| `pictures/paper.bmp` | an empty white picture, 320 x 180. `picture` paints on a copy of it |

`message.grey` has no notes. Each picture is 80 x 45 dots, one byte a dot from 0 (black) to 255 (white), the top row first. One picture has 3600 bytes, and picture n starts at place n x 3600.

The script wrote the dates into the three MP4 files. It is `code/tools/make-ch18-videos.py`, and it uses the free tool ffmpeg. You don't need either of them to run the programs.
