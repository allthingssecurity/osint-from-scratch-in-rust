# Chapter 24: the shop that isn't there

How old is a website, where do its links go, and whose words does it use? No crates are needed, and nothing here needs the internet.

```
cargo run -q --bin age
cargo run -q --bin links
cargo run -q --bin saved
cargo run -q --bin same
cargo test
```

1. `age` reads the record of the name and counts the days: 22.
2. `links` prints all links and all picture names of the page. Two links go nowhere, and one goes to another shop.
3. `saved` prints the days on which the web archive saved each of the two websites.
4. `same` compares each sentence with two other shops. Five of eight sentences are the same as Sunny Lane's. Pedal House never gets above 28 percent.

What the programs printed for the book is in the folder `results`. (`record.txt` and `page.txt` there are parts of the data files.)

## The files

Everything in `data` is invented: the three shops, their texts, the records, the archive and the drawings of the bicycles. Names that end in `.example` are kept free for books, so nobody can own them.

- `city-wheel.html` and `sunny-lane-2019.html`: the two pages. Open them in your browser. `city-wheel.txt` and `sunny-lane-2019.txt` have only their words, one sentence in each line. `pedal-house.txt` is a third shop.
- `city-wheel-bikes-record.txt` and `sunny-lane-cycles-record.txt`: the records of the names. True records have more lines. One of them can name a person, and we don't look at that.
- `archive.txt`: the days on which the archive saved a page.
- `pictures`: two drawings.

The script `make-ch24-shops.py` in `code/tools` made them. You don't need it to run the programs. Like the code, these files are under the MIT licence.
