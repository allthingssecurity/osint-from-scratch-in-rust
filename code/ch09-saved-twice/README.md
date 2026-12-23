# Chapter 9: saved twice

See what changes when a picture is saved as a JPEG again, and why that is a weak clue. All pictures are drawings made for the book.

```
cargo run -q --bin rounding
cargo run -q --bin compare
cargo run -q --bin measure
cargo test
```

1. `rounding` rounds four numbers twice. With the same step, the second time changes nothing.
2. `compare` saves four pictures, `photos/change-75.bmp`, `change-90.bmp`, `change-twin.bmp` and `change-sent.bmp`. Bright dots have changed a lot.
3. `measure` prints how much four small squares have changed. With quality 75 only the board changes. With the other qualities the untouched lamp changes too.

The pictures in `photos`: `board` is the tree (saved once with quality 75) with a board put in afterwards. In `twin` the same board was there from the start. `sent` is
`board`, saved once more with 75. A name with `again` and a number is a picture that was saved again with that quality.

What the programs printed for the book is in the folder `results`. Nothing here needs the internet.

The script that made the pictures is `code/tools/make-ch09-pictures.py`. You don't need it to run the programs. To make them again, you need
Python with Pillow, `rsvg-convert` and `magick`. Run the script for chapter 6 first, both from the book's folder.
