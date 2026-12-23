# Chapter 7: seen before

Shrink a picture to 8 by 8 squares, ask of each one if it's brighter than the average, and count how many answers differ. All pictures are drawings made for
the book.

```
cargo run -q --bin squares
cargo run -q --bin draw
cargo run -q --bin copies
cargo run -q --bin search
cargo run -q --bin lamp
cargo test
```

1. `squares` saves `photos/tree-squares.bmp`: the tree picture as the program sees it.
2. `draw` prints the 64 answers, `#` for yes and `.` for no.
3. `copies` compares the tree picture with six changed copies. The counts are 0, 0, 0, 1, 7 and 4.
4. `search` compares it with the twelve pictures of the box. It marks number 6 (count 2) and number 7 (count 0).
5. `lamp` compares it with `photos/tree-no-lamp.bmp`. 4 answers differ, all in the middle.

What the programs printed for the book is in the folder `results`. Nothing here needs the internet. The first runs take a moment longer, because
cargo has to build the programs.

The script that drew the pictures is `code/tools/make-ch07-pictures.py`. You don't need it to run the programs. To draw them again, you need
Python with Pillow, `rsvg-convert` and `magick`. Run `make-ch06-pictures.py` first, both from the book's folder.
