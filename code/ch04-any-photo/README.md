# Chapter 4: any photo, any phone

Read the spot on the earth from any JPEG photo. The photos are drawings made for the book.

```
cargo run -q --bin letters
cargo run -q --bin check
```

1. `letters` shows the first 64 bytes of `photos/tree-backwards.jpg`. Look for `II` at the end of the second row.
2. `check` looks at five photos. Two have the same spot, and three get a sentence that says what is missing.

To check your own photo, copy it into `photos`, add its name to the row in `src/bin/check.rs`, and run `check`.
It works with JPEG files.

The photos:

- `tree.jpg`: the drawing from the story.
- `tree-backwards.jpg`: the same, with all numbers in the notes written backwards.
- `tree-no-spot.jpg`: the notes have a date, but no spot.
- `tree-sent.jpg`: saved again without its notes.
- `tree-cut.jpg`: only the first 240 bytes. It won't open in a photo viewer.

`python3 ../tools/make-ch04-copies.py` makes the backwards, no-spot and cut copies again. What the programs printed for us is in
`../../results`, in the files that start with `ch04`. `cargo test` runs the checks.
