# Chapter 26: who owns the owner?

Follow a chain of companies, from one record to the next. No crates are needed, and nothing here needs the internet.

```
cargo run -q --bin card
cargo run -q --bin chain
cargo run -q --bin names
cargo run -q --bin old
cargo run -q --bin circle
cargo test
```

1. `card` prints one record.
2. `chain` goes from Jaguar Land Rover Limited to its parent, and on to the parent of the parent. That makes three companies.
3. `names` looks for two names. The first belongs to two records, and the second has moved from one company to another.
4. `old` prints a record that was last changed in 2019.
5. `circle` walks through three invented companies that own each other in a circle, and stops after 10.

What the programs printed for the book is in the folder `results`.

## The files

`companies.txt` has seven true records from GLEIF, the Global Legal Entity Identifier Foundation (https://www.gleif.org). We asked for them on **23 December 2026**, and they may have changed since then.
GLEIF gives its data away under CC0, so everybody may use it. GLEIF has nothing to do with this book.

Each line has nine pieces: number, name, name before, country of the official address, state, last changed, parent, reason, next.

- **parent** is the number of the company that includes this one in its yearly accounts. It doesn't say who owns the shares.
- **reason** is there if no parent is named. NON_CONSOLIDATING: whoever controls it doesn't include it in such accounts. NON_PUBLIC: the company doesn't say. NO_KNOWN_PERSON: it knows of nobody who controls it.
- **next** is the company that came after a closed one.

We left out all addresses, the other companies that we found, and every record whose owner is a person. The day of a change is in world time. The script is `make-ch26-table.py` in `code/tools`.

`circle.txt` is invented.
