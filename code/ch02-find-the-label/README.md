# Chapter 2: find the label

Follow the labels in a photo's notes to the date when it was taken. The photos are drawings made for the book.

```
cargo run -q --bin labels
cargo run -q --bin taken
cargo run -q --bin two_dates
```

1. `labels` prints the four lines of the first list.
2. `taken` prints `taken: 2024:08:14 16:05:00`.
3. `two_dates` looks at `photos/tree-saved.jpg`, which was saved again later. It has two dates, with different labels.
