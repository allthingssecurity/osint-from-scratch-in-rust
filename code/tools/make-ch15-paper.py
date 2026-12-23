"""The empty sheets of paper on which the programs of chapters 15 and 16 draw: white BMP files, 24 bits, 54 bytes before the dots.
    python3 code/tools/make-ch15-paper.py       # from the book's folder"""
import struct


def paper(name, width, height):
    dots = width * height * 3
    head = b"BM" + struct.pack("<IIIIiiHHIIiiII", 54 + dots, 0, 54, 40, width, height, 1, 24, 0, dots, 2835, 2835, 0, 0)
    open(name, "wb").write(head + b"\xff" * dots)


paper("code/ch15-see-a-sound/pictures/paper.bmp", 900, 256)         # 12 seconds: 300 pieces, 3 dots each
paper("code/ch16-heard-before/pictures/paper.bmp", 900, 256)
paper("code/ch16-heard-before/pictures/paper-long.bmp", 1000, 256)  # 20 seconds: 500 pieces, 2 dots each
