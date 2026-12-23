# OSINT from Scratch in Rust: the code

This is the code for the book **OSINT from Scratch in Rust: Become a digital detective: check photos, sounds, videos and places**,
by Shashank Mohan Jain. You build small tools that check a picture: when it was taken, where, and if somebody changed it. No crates are needed.

**The rule of the book:** we look into places, things and events. We never look into a person.

You need Rust. If you don't have it yet, get it from https://rustup.rs. The pictures are in the folders, so nothing has to be downloaded.

## Start here

```
cd code/ch00-before-you-start
cargo run -q
```

It should print `Hello, Anu. Rust is ready.` Then go to the next folder and follow its README.

## What the tools do

| Folder | What you build |
|---|---|
| `ch01`, `ch02` | read the hidden date in a photo, change it, and find out which date it is |
| `ch03`, `ch04` | find the spot where a photo was taken, also in your own photos |
| `ch05` | a fingerprint that shows if a file was changed |
| `ch06` | make a dark corner bright and see what was hidden |
| `ch07` | find the same picture again in a box of others |
| `ch08` | find a piece that was copied inside a picture |
| `ch09` | see what changes when a picture is saved again, and why that misleads |

More chapters will follow: places, sounds, videos and the bigger world.

The pictures are drawings made for the book, not photos.

## How it is laid out

- `code/chNN-*`: one folder for each chapter, with its own README. Each folder works on its own.
- `code/tools`: the scripts that drew the pictures. You don't need them to run the tools.
- `results`: what each program printed on the author's Mac.

The code is under the MIT licence.
