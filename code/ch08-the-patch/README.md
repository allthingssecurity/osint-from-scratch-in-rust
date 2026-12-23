# Chapter 8: the patch

Cut a picture into 600 squares, compare every square with every other one, and find a piece that was copied inside the picture. All pictures are drawings made for
the book.

```
cargo run -q --bin all
cargo run -q --bin steps
cargo run -q --bin mark
cargo run -q --bin limits
cargo test
```

1. `all` finds about 5000 equal pairs in both pictures. They are nearly all sky, grass and road.
2. `steps` skips the plain squares and counts how far apart the equal ones are. In `photos/tree-no-lamp.bmp`, step 11 has 22 pairs.
3. `mark` saves `photos/marked.bmp`. The red squares are there twice.
4. `limits` tries five other covered pictures, and finds almost nothing in them.

What the programs printed for the book is in the folder `results`. Nothing here needs the internet.

The script that made the pictures is `code/tools/make-ch08-pictures.py`. You don't need it to run the programs. To make them again, you need
Python with Pillow and `magick`. Run the scripts for chapters 6 and 7 first, all from the book's folder.
