# Chapter 29: the last case

A photo, a second photo, a video and a sound: did the old pier fall into the lake? No crates are needed, and nothing here needs the internet. Each program takes a second or less, after the first build.

```
cargo run -q --bin prints
cargo run -q --bin notes
cargo run -q --bin copies
cargo run -q --bin shadow
cargo run -q --bin made
cargo run -q --bin crashes
cargo run -q --bin distance
cargo run -q --bin both_phones
cargo run -q --bin noise
cargo run -q --bin windows
cargo test
```

1. `prints` writes the evidence log: name, size and fingerprint of four files (chapter 5).
2. `notes` reads the day and the spot of the photos: 31 December 2026, 14:36, and 12.9971 N, 77.6662 E. The second photo has no notes (chapters 2 to 4).
3. `copies` compares the first photo with the second one (2 of 64 differ) and with six old prints (10 to 41 of 64). Our limit is 5 (chapter 7).
4. `shadow` prints the times when the post has such a shadow: about ten in the morning, or 14:25 to 14:40 (chapters 11 and 21).
5. `made` reads the date of the video file: 14:32 in India (chapter 18).
6. `crashes` prints the beats of the splashes and the crashes. A beat is 1/25 of a second (chapter 20).
7. `distance` looks for the gap between splash and crash: 5 beats, four times. So the camera was between 69 and 96 metres away.
8. `both_phones` slides one row of crashes along the other: 36 beats, four times.
9. `noise` compares half a second without a crash. A copy gives 100 of 100. The other phone gives 52, like two coins.
10. `windows` finds the time that is in all the windows of `windows.txt`: 14:32 (chapter 27).

What the programs printed for the book is in the folder `results`.

## The files

- `evidence`: the message. `photo.bmp` and `photo-2.bmp` are the two photos, unpacked and made smaller. `video.grey` and `video.wav` are the pictures and the sound of `video.mp4`, unpacked with ffmpeg: 250 grey pictures of 80 x 45 dots, and 8000 numbers of sound a second. Turn the volume down before you play the sounds.
- `box`: six old prints. Number 4 is the same pier, whole. On its back: *March 2019. The pier, looking north. Posts 2 metres, slabs 50 centimetres.*
- `your-turn`: the picture for "Your turn".
- `form.txt`: an empty report for your own cases.
- `src`: one file for each job. Above each function it says which chapter it's from. Only `splashes` (the flashes of chapter 20 with a smaller limit) and `same_side` are new.

Everything here is invented. There's no such pier at this lake, and nobody filmed anything. The spot in the notes is the middle of the lake, so that it points to nobody's house. The scripts are `code/tools/make-ch29-evidence.py` and `figures/src/ch29.py`. You don't need them to run the programs.
