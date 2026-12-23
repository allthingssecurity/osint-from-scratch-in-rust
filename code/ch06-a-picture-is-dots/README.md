# Chapter 6: a picture is dots

Find any dot of a picture in its file, read its red, green and blue, and make a dark corner brighter. All pictures are drawings made for the book.

```
cargo run -q --bin size
cargo run -q --bin colours
cargo run -q --bin dark
cargo run -q --bin brighter
cargo test
```

1. `size` says that `photos/tree.bmp` has 720054 bytes, 600 dots in a row and 400 rows.
2. `colours` prints one dot of `photos/small.bmp` (red 200, green 60, blue 40) and one of the tree picture.
3. `dark` prints four dots of `photos/evening.bmp`. They all look black, but on the right the numbers aren't 0.
4. `brighter` saves `photos/evening-bright.bmp`. Open it next to `evening.bmp`: there is a board on the right, and the left stays black.

What the programs printed for the book is in the folder `results`. Nothing here needs the internet.

The script that drew the pictures is `code/tools/make-ch06-pictures.py`. You don't need it to run the programs. To draw them again, you need
Python with Pillow, `rsvg-convert` and `magick`, and you start it from the book's folder.
