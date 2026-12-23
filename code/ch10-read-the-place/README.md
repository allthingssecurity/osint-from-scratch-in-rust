# Chapter 10: read the place

Find out at which lake a picture was made, from three things in it: a railway, a water tower and a metro station.

```
cargo run -q --bin lakes
cargo run -q --bin station
cargo run -q --bin ask
cargo run -q --bin limits
cargo run -q --bin close_by
cargo test
```

1. `lakes` prints the 13 lakes in the list.
2. `station` says how far it is from one lake to the metro station: 257 metres.
3. `ask` asks three questions with a limit of 1000 metres. One lake is left, Benniganahalli Lake.
4. `limits` asks again with other limits. With 900 no lake is left, and with 1100 there are two.
5. `close_by` prints the distances for every lake.

What the programs printed for the book is in the folder `results`. Nothing here needs the internet.

## The list of places

`places.txt` has one place on each line: the kind, how far north, how far east, and the name. A lake stands for its middle. A railway line is a row of spots, about
100 metres apart. Water towers often have no name on the map.

The list covers a square of about 12 by 12 kilometres in Bangalore. We took only lakes with a name, of 1 hectare or more (a square of 100 by 100 metres), and at least 1 km away from the edge
of the square.

**Whose data is it?** © OpenStreetMap contributors, Overture Maps Foundation (release 2026-12-16). The data is under the Open Database License (ODbL) 1.0, and so is our
list: https://opendatacommons.org/licenses/odbl/1-0/. If you pass the list on, keep the credit and the licence. The programs are under the MIT licence, as in the rest of the book.

The script that made the list is `code/tools/make-ch10-places.py`. The picture in the chapter is a drawing, made by `code/tools/make-ch10-picture.py`.
