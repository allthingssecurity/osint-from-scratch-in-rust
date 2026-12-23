# Chapter 5: lock up the evidence

Take a fingerprint of a file, so that you can show later that nobody changed it. The photo is a drawing made for the book.

```
cargo run -q --bin swap
cargo run -q --bin trick
cargo run -q --bin one_byte
cargo run -q --bin log
cargo run -q --bin log >> evidence.txt
```

1. `swap` prints two different times with the same sum. The first home-made fingerprint is fooled.
2. `trick` does the same to the second one, and saves the changed photo as `photos/tree-morning.jpg`.
3. `one_byte` prints two SHA-256 fingerprints. Only one byte of the photo is different, but they look quite different.
4. `log` prints one line for the evidence log. The photo's fingerprint starts with `d36b8781`.
5. With `>> evidence.txt` the line goes to the end of that file, and you see nothing on the screen.

`src/sha256.rs` is SHA-256, written after the public recipe. `cargo test` checks it with published examples.

`python3 ../tools/make-ch05-pair.py` puts the two photos side by side for the book. `cargo test` runs the checks.
