# Chapter 25: is my own door open?

**Only your own.** This tool is for your own website on your own computer. Never try the doors of somebody else's site. It can be a crime, even if you only want to help.
So the address 127.0.0.1 ("this computer") is written into the program, and it asks only for a few names from our example.

No crates are needed, and nothing here needs the internet. You need two terminal windows, both in this folder.

In the first one, start Anu's site. It runs until you hold Ctrl and press C:

```
cargo run -q --bin serve
```

You can open http://127.0.0.1:8025/ in your browser now. In the second window:

```
cargo run -q --bin one
cargo run -q --bin check
cargo run -q --bin spot
```

1. `one` asks for `notes.txt` and prints the whole answer.
2. `check` asks for six names and says which doors are open.
3. `spot` asks for the photo of the nest and reads the place in its notes.

Then stop the server in the first window, and start the repaired site:

```
cargo run -q --bin serve_after
```

Run `check` and `spot` again. Three doors are closed now, and the photo has no notes.

If door 8025 is taken, stop the other server, or write another number for `PORT` in `src/lib.rs`.

`cargo test` starts its own server behind a free door, so you don't have to start one.
What the programs printed for the book is in the folder `results`.

## The files

- `src/server.rs`: a very small web server, ready to use. It answers only this computer, and it only sends files from one folder. It's for learning. Don't use it for a site on the internet.
- `site-before`: the site with a few doors open by mistake. `site-after`: the same site after the repair.

The site, the notes and the nest are invented, and the photos are drawings. The spot in the photo is the middle of the lake from chapter 10, so there's only water.
The script `make-ch25-site.py` in `code/tools` made both folders. You don't need it to run the programs. Like the code, these files are under the MIT licence.
