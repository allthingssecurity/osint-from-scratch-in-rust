# Chapter 3: where was it taken?

Read the spot on the earth from a photo's notes. The photo is a drawing made for the book.

```
cargo run -q --bin third_list
cargo run -q --bin spot
```

1. `third_list` prints four lines. Two of them "look at" a number that is far too big: there, a letter sits in the line itself.
2. `spot` prints `12.9763 N` and `77.5929 E`. Type `12.9763, 77.5929` into any map.

These programs only work with `photos/tree.jpg`. The next chapter makes them ready for your own photos.
