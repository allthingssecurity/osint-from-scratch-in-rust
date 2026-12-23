# Chapter 1: the photo that talks

Look at the bytes of a photo, find a date in them, and change it. The photo is a drawing made for the book.

```
cargo run -q --bin numbers
cargo run -q --bin letters
cargo run -q --bin change
```

1. `numbers` says that the photo is 40742 bytes long and prints the first 16.
2. `letters` prints rows of dots with a few words in them. Look for `2024:08:14`.
3. `change` writes a new photo, `photos/tree-today.jpg`, with today's date from the story in it. The old photo stays as it was.
