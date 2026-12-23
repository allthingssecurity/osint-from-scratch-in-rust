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
| `ch10` | find the lake that has all the things in a picture close by |
| `ch11` | tell the time from the length of a shadow |
| `ch12` | find the spot from a line of hills |
| `ch13` | ask the weather record about one day |
| `ch14` | compare two satellite pictures of one lake |
| `ch15` | turn a sound into a picture |
| `ch16` | find out if a sound is a piece of an old recording |
| `ch17` | find the time of a recording from the hum of the power lines |
| `ch18` | look inside a video file and read its date |
| `ch19` | find out if a video is a piece of an old one |
| `ch20` | measure how far away a camera was, from flash and bang |
| `ch21` | line up two videos and find the place on a map |
| `ch22` | find the plane behind a light, and ask why ships fall silent |
| `ch23` | count how many reports there are behind many news pages |
| `ch24` | find out how old a website is and where its text comes from |
| `ch25` | check your own website, and only your own |
| `ch26` | follow a chain of companies to the top |
| `ch27` | find the time that fits all clues, and count your sources |
| `ch28` | count how much a clue is worth |
| `ch29` | the last case: a photo, a video and a sound, checked with tools from the whole book |

The pictures in chapters 1 to 13 are drawings made for the book, not photos. The satellite pictures in chapter 14 are true ones.
The sounds and videos in chapters 15 to 22 and 29 are made by our own scripts, and the pier in chapter 29 is invented. Turn the volume down before you play them.
The maps, the heights of the hills and the weather are true data too.

## Where the data comes from

- Maps (chapters 10 and 14): © OpenStreetMap contributors, Overture Maps Foundation. Our small extracts are shared under the ODbL, https://opendatacommons.org/licenses/odbl/
- Satellite pictures (chapter 14): contains modified Copernicus Sentinel data 2026.
- Heights (chapter 12): Copernicus WorldDEM-30. The full notice is in the README of that chapter.
- Planes (chapter 22): contains information from adsb.lol, made available under the Open Database License (ODbL) 1.0. The list `planes.txt` is under the same licence: https://opendatacommons.org/licenses/odbl/1-0/
- Ships (chapter 22): NOAA, Marine Cadastre. Free of rights (CC0).
- News (chapter 23): The GDELT Project, https://www.gdeltproject.org/
- The earthquake (chapter 23): U.S. Geological Survey.
- Companies (chapter 26): GLEIF. Free of rights (CC0). Asked on 23 December 2026.
- The British power grid (chapter 17): Supported by National Energy SO Open Data. NESO has nothing to do with this book.
- Weather (chapter 13): NOAA, Global Historical Climatology Network Daily. NOAA has nothing to do with this book.

## How it is laid out

- `code/chNN-*`: one folder for each chapter, with its own README. Each folder works on its own.
- `code/tools`: the scripts that drew the pictures. You don't need them to run the tools.
- `results`: what each program printed on the author's Mac.

The code is under the MIT licence. The data files have their own rules, as said above.
