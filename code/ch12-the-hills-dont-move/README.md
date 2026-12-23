# Chapter 12: the hills don't move

Find the spot from which a line of hills looks as it does in a picture. No crates are needed, and nothing here needs the internet.

```
cargo run -q --bin row
cargo run -q --bin look
cargo run -q --bin search
cargo run -q --bin finer
cargo test
```

1. `row` takes eight heights in a row and prints how steeply your eye has to climb to each of them. The biggest climb makes the skyline.
2. `look` prints the skyline of one spot in 13 directions, and how badly it misses the picture.
3. `search` tries one spot every kilometre. The best one in the list is a wrong one.
4. `finer` looks closer around the five best spots. One of them goes down to a miss of 1.0: column 188, row 195.

What the programs printed for the book is in the folder `results`. One more test looks at all 82,500 spots and takes some seconds: `cargo test -- --ignored`.

## The heights

`heights.txt` has 275 rows of 300 heights, in metres above the sea, one for every 100 metres. The first one is at 13.5 degrees north and 77.55 degrees east.
The rows go to the south, and the numbers in a row go to the east. One degree is 111 km to the south and 108 km to the east here. Each height takes 5 bytes: 4 digits, then a space or the end of the line.

These are true heights of the land around the Nandi Hills, north of Bangalore. They include trees and buildings. We picked them out of the Copernicus WorldDEM-30 and rounded them, so they are changed data.

"produced using Copernicus WorldDEM-30 © DLR e.V. 2010-2014 and © Airbus Defence and Space GmbH 2014-2018 provided under COPERNICUS by the European Union and ESA; all rights reserved"

"The organisations in charge of the Copernicus programme by law or by delegation do not incur any liability for any use of the Copernicus WorldDEM-30."

If you pass `heights.txt` on, changed or not, pass these two notes on with it, and ask the next person to do the same. The licence is free of charge and worldwide. It isn't the licence of our code.
Nobody at Copernicus, ESA, DLR or Airbus has checked or approved this book.

## The picture

The picture in the chapter is our drawing. The script `code/tools/make-ch12-heights.py` drew its hills from the full heights, as seen from 13.3245 N 77.7236 E.
The script also made `heights.txt` and the map. You don't need it to run the programs.
