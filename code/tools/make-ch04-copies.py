"""Make the test copies of photos/tree.jpg: notes written backwards (II), notes without a spot, and a file cut off after 240 bytes.
Only the notes are touched, never the colours.
Run it from the chapter's folder: python3 ../tools/make-ch04-copies.py"""
SIZE = {1: 1, 2: 1, 3: 2, 4: 4, 5: 4, 7: 1}   # bytes in one number, by sort
START = 30
good = open("photos/tree.jpg", "rb").read()


def u(place, n):
    return int.from_bytes(good[START + place:START + place + n], "big")


back = bytearray(good)


def flip(place, n):
    back[START + place:START + place + n] = good[START + place:START + place + n][::-1]


def flip_list(at):
    flip(at, 2)
    for i in range(u(at, 2)):
        line = at + 2 + 12 * i
        label, sort, many = u(line, 2), u(line + 2, 2), u(line + 4, 4)
        numbers = many * (2 if sort == 5 else 1)      # a fraction is two numbers
        for place, n in ((line, 2), (line + 2, 2), (line + 4, 4)):
            flip(place, n)
        total = numbers * SIZE[sort]
        value = line + 8
        if total > 4:
            value = u(line + 8, 4)
            flip(line + 8, 4)
        for k in range(numbers):
            flip(value + k * SIZE[sort], SIZE[sort])
        if label in (34665, 34853):
            flip_list(u(line + 8, 4))
    flip(at + 2 + 12 * u(at, 2), 4)                  # where the next list is


back[START:START + 2] = b"II"
flip(2, 2)
flip(4, 4)
flip_list(8)
open("photos/tree-backwards.jpg", "wb").write(back)

# no spot: the first list has three lines, and the bytes of the third list are empty
none = bytearray(good)
none[START + 8:START + 10] = (3).to_bytes(2, "big")
none[START + 10 + 36:START + 10 + 48] = bytes(12)
none[START + 124:START + 226] = bytes(102)
open("photos/tree-no-spot.jpg", "wb").write(none)

open("photos/tree-cut.jpg", "wb").write(good[:240])
