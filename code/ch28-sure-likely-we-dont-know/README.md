# Chapter 28: sure, likely, we don't know

What is a clue worth? Take two groups, keep the ones where the clue says yes, and count again. No crates are needed, and nothing here needs the internet.

```
cargo run -q --bin dog
cargo run -q --bin one_clue
cargo run -q --bin two_clues
cargo run -q --bin same_twice
cargo test
```

1. `dog`: a dog barks, and 9 of 27 barks have a visitor behind them.
2. `one_clue`: a good clue and a useless one, for 1,000 messages.
3. `two_clues`: the dog barks, and the gate squeaks too. Now it's 6 of 9.
4. `same_twice`: the same bark, heard by two people, changes nothing. The last line shows the mistake of counting it as a new clue.

What the programs printed for the book is in the folder `results`.

All numbers in these programs are **made up**. Change them, and see what a clue is worth then. The programs use whole numbers, so what is left over in a division is thrown away.
