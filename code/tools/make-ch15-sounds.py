"""The sounds of chapters 15 and 16. Everything is calculated here: nothing was recorded, and there are no voices.
    python3 code/tools/make-ch15-sounds.py       # from the book's folder; needs numpy
Each file is a WAV: 44 bytes of notes, then 8000 numbers a second, two bytes each, one channel.
The message is a piece of box 5: it starts at 4.02 seconds, is half as loud, and has other noise on top.
At the end the script prints the length, the biggest number and the biggest number of the first half second."""
import wave
import numpy as np
R = 8000
A, B = "code/ch15-see-a-sound/sounds/", "code/ch16-heard-before/sounds/"
rng = np.random.default_rng(15)


def noise(n, smooth=1):
    """Noise; the bigger `smooth`, the deeper it sounds."""
    s = np.convolve(rng.normal(0, 1, n + smooth), np.ones(smooth) / smooth, "same")[:n]
    return s / s.std()


def hum(n):
    """The hum of an electric cable, 50 swings a second, with its overtone."""
    t = np.arange(n) / R
    return .014 * np.sin(2 * np.pi * 50 * t) + .009 * np.sin(2 * np.pi * 100 * t + 1)


def add(s, at, part):
    i = int(at * R); n = min(len(part), len(s) - i); s[i:i + n] += part[:n]


def rocket(s, at, low, high, long, loud=.2):
    """A whistle that rises, a short gap, a bang that fades, and some crackle."""
    t = np.arange(int(long * R)) / R; u = t / long
    f = low + (high - low) * u ** .8 + 18 * np.sin(2 * np.pi * 7 * t)
    turn = 2 * np.pi * np.cumsum(f) / R
    w = np.minimum(1, t / .15) * np.minimum(1, (long - t) / .05) * (.8 + .2 * np.sin(2 * np.pi * 11 * t))
    add(s, at, loud * w * np.sin(turn))
    t = np.arange(int(.9 * R)) / R
    bang = (noise(len(t), 3) * .5 + noise(len(t), 12) * .8) * np.exp(-t / .13) * np.minimum(1, t / .004)
    add(s, at + long + .15, .26 * bang)
    for _ in range(9):
        k = np.arange(200)
        add(s, at + long + .35 + rng.uniform(0, .5), .09 * rng.normal(0, 1, 200) * np.exp(-k / 35))


def finish(s, peak, soft=.2):
    """Start and end softly, and set the biggest number (32767 is the most that fits)."""
    k = int(soft * R); s = s.copy(); s[:k] *= np.linspace(0, 1, k); s[-k:] *= np.linspace(1, 0, k)
    return s / abs(s).max() * peak


def save(name, s):
    s = np.rint(s).astype("<i2")
    with wave.open(name, "wb") as w:
        w.setnchannels(1); w.setsampwidth(2); w.setframerate(R); w.writeframes(s.tobytes())
    print(f"{name}: {len(s) / R:.1f} s, biggest {abs(s.astype(int)).max()}, first half second {abs(s[:R // 2].astype(int)).max()}")


n = 20 * R
t = np.arange(n) / R
# box 5: the old recording, and the message that was cut out of it
old = noise(n) * .008 + hum(n)
for at, low, high, long in ((1.2, 900, 2100, 1.1), (5.0, 1000, 2500, .9), (8.1, 800, 1900, 1.3), (12.4, 1100, 2600, .8), (16.4, 900, 2300, 1.2)):
    rocket(old, at, low, high, long)
old = finish(old, 26000)
start = round(4.02 * R)
cut = old[start:start + 12 * R] / 2
message = cut + noise(12 * R) * 220
save(A + "message.wav", finish(message, abs(message).max()))
save(B + "message.wav", finish(message, abs(message).max()))
# box 3: other fireworks; the third rocket is the same sort as the first one in the message
other = noise(n) * .008 + hum(n)
for at, low, high, long in ((.7, 900, 2200, 1.0), (4.2, 1000, 2400, 1.2), (9.4, 1000, 2500, .9), (13.0, 1000, 2500, 1.1), (17.1, 900, 2100, .9)):
    rocket(other, at, low, high, long)
# box 1: rain, with drops
rain = noise(n) * .1 * (1 + .25 * np.sin(2 * np.pi * t / 7)) + hum(n)
for _ in range(260):
    k = np.arange(240); add(rain, rng.uniform(.3, 19.8), rng.uniform(.05, .3) * np.sin(2 * np.pi * rng.uniform(700, 2400) * k / R) * np.exp(-k / 50))
# box 2: a train horn, two blasts, over the rumble of the train
train = noise(n, 30) * .03 + noise(n) * .008 + hum(n)
for at, long in ((3.0, 2.6), (6.6, 4.2), (13.5, 2.6)):
    k = np.arange(int(long * R)) / R; w = np.minimum(1, k / .25) * np.minimum(1, (long - k) / .4)
    for f, a in ((310, .1), (370, .1), (465, .08), (620, .05), (740, .05), (930, .04), (1240, .02)):
        add(train, at, a * w * np.sin(2 * np.pi * f * k + f))
# box 4: frogs, short pulses again and again
frogs = noise(n) * .02 + hum(n)
for f, first, gap in ((620, .9, 1.35), (900, 1.6, 1.9), (1450, .5, 1.05)):
    at = first
    while at < 19:
        k = np.arange(int(.32 * R)) / R
        add(frogs, at, .13 * np.sin(2 * np.pi * f * k * (1 + .12 * k)) * (.5 - .5 * np.cos(2 * np.pi * 38 * k)) * np.sin(np.pi * k / .32))
        at += gap * rng.uniform(.85, 1.2)
# box 6: a bell
bell = noise(n) * .006 + hum(n)
for i in range(6):
    k = np.arange(int(3.4 * R)) / R
    for f, a, fade in ((420, .1, 1.6), (840, .12, 1.1), (1010, .07, .9), (1260, .06, .7), (1690, .05, .5), (2280, .04, .3), (2950, .025, .2)):
        add(bell, 1.0 + i * 3.1, a * np.sin(2 * np.pi * f * k) * np.exp(-k / fade) * np.minimum(1, k / .004))
for number, s, peak in ((1, rain, 15000), (2, train, 20000), (3, other, 24000), (4, frogs, 16000), (5, old, 26000), (6, bell, 20000)):
    save(B + f"box-{number}.wav", s if number == 5 else finish(s, peak, 1.5 if number == 1 else .2))
# chapter 15: a steady tone to test with, and 12 seconds each of the bell and the rain
save(A + "tone.wav", finish(np.sin(2 * np.pi * 1000 * t[:12 * R]), 10000))
save(A + "bell.wav", finish(bell[:12 * R], 18000))
save(A + "rain.wav", finish(rain[:12 * R], 15000, 1.5))
# chapter 16: the message again, made harder to find
save(B + "noisy.wav", finish(message + noise(12 * R) * 1400, abs(message).max()))
save(B + "very-noisy.wav", finish(message + noise(12 * R) * 14000, abs(message).max()))
i = np.arange(0, 12 * R - 1, 1.03)
save(B + "faster.wav", finish(np.interp(i, np.arange(12 * R), message), abs(message).max()))
