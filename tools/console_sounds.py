#!/usr/bin/env python3
"""Synthesise the SNES, NES and PSX insert and eject sounds.

    python3 tools/console_sounds.py [--check]

Writes `crates/slot/assets/{snes,nes,psx}_*.pcm`: 48 kHz, signed 16-bit little-endian, mono,
the same as `insert.pcm`. Everything is made here from noise, sine sweeps and resonant
pings, nothing is sampled. With `--check` it also prints each clip's length, peak, the time of
its loudest sample (what `Sfx::lead` declares), DC offset and spectral centroid.
"""
import os
import sys

import numpy as np

HZ = 48_000
OUT = os.path.join(os.path.dirname(__file__), "..", "crates", "slot", "assets")
rng = np.random.default_rng(0x5107)


def t_axis(n):
    return np.arange(n) / HZ


def noise(n):
    return rng.standard_normal(n)


def biquad(x, kind, f, q):
    w0 = 2 * np.pi * f / HZ
    alpha = np.sin(w0) / (2 * q)
    cw = np.cos(w0)
    if kind == "bp":
        b = [alpha, 0, -alpha]
    elif kind == "lp":
        b = [(1 - cw) / 2, 1 - cw, (1 - cw) / 2]
    else:
        b = [(1 + cw) / 2, -(1 + cw), (1 + cw) / 2]
    a = [1 + alpha, -2 * cw, 1 - alpha]
    b = np.array(b) / a[0]
    a = np.array(a) / a[0]
    y = np.zeros(len(x))
    x1 = x2 = y1 = y2 = 0.0
    for i, v in enumerate(x):
        o = b[0] * v + b[1] * x1 + b[2] * x2 - a[1] * y1 - a[2] * y2
        y[i] = o
        x2, x1, y2, y1 = x1, v, y1, o
    return y


def at(n, start, sig):
    out = np.zeros(n)
    i = int(start * HZ)
    sig = sig[: max(0, n - i)]
    out[i : i + len(sig)] += sig
    return out


def decay(n, tau):
    return np.exp(-t_axis(n) / tau)


def thump(dur, f0, f1, tau, amp):
    n = int(dur * HZ)
    t = t_axis(n)
    f = f1 + (f0 - f1) * np.exp(-t / (tau * 0.7))
    ph = 2 * np.pi * np.cumsum(f) / HZ
    return amp * np.sin(ph) * np.exp(-t / tau)


def ping(dur, f, q, tau, amp):
    n = int(dur * HZ)
    burst = np.zeros(n)
    burst[:8] = noise(8)
    y = biquad(burst, "bp", f, q)
    y = y / (np.abs(y).max() + 1e-9)
    return amp * y * np.exp(-t_axis(n) / tau)


def tick(dur, hp, tau, amp):
    n = int(dur * HZ)
    y = biquad(noise(n), "hp", hp, 0.7)
    y = y / (np.abs(y).max() + 1e-9)
    return amp * y * np.exp(-t_axis(n) / tau)


def bell(dur, f, tau, amp, detune=1.0):
    n = int(dur * HZ)
    t = t_axis(n)
    return amp * np.sin(2 * np.pi * f * t) * np.exp(-t / tau) * (1 + 0.0 * detune)


def finish(x, peak=0.55):
    x = x - x.mean()
    x = biquad(x, "hp", 24, 0.7)
    x = biquad(x, "lp", 9500, 0.6)
    fade = int(0.025 * HZ)
    x[-fade:] *= 0.5 * (1 + np.cos(np.linspace(0, np.pi, fade)))
    head = int(0.0008 * HZ)
    x[:head] *= np.linspace(0, 1, head)
    x = x / np.abs(x).max() * peak
    return np.round(x * 32767).astype("<i2")


def snes_insert():
    n = int(0.34 * HZ)
    x = np.zeros(n)
    x += at(n, 0.000, tick(0.03, 2200, 0.004, 0.18))
    x += at(n, 0.028, tick(0.03, 2600, 0.004, 0.22))
    x += at(n, 0.052, ping(0.05, 1600, 3, 0.012, 0.16))
    x += at(n, 0.080, thump(0.26, 170, 62, 0.075, 1.0))
    x += at(n, 0.080, ping(0.08, 950, 2.2, 0.014, 0.55))
    x += at(n, 0.080, tick(0.01, 3500, 0.0018, 0.35))
    x += at(n, 0.083, bell(0.2, 236, 0.07, 0.22))
    return finish(x)


def snes_eject():
    n = int(0.36 * HZ)
    x = np.zeros(n)
    x += at(n, 0.008, tick(0.012, 3000, 0.0022, 0.7))
    x += at(n, 0.010, ping(0.1, 1300, 4, 0.02, 0.8))
    t = t_axis(int(0.22 * HZ))
    wob = np.sin(2 * np.pi * 540 * t + 3.0 * np.sin(2 * np.pi * 28 * t))
    x += at(n, 0.012, 0.35 * wob * np.exp(-t / 0.06))
    x += at(n, 0.014, thump(0.12, 210, 110, 0.03, 0.45))
    x += at(n, 0.07, biquad(noise(int(0.08 * HZ)), "bp", 3200, 2.0) * 0.06 * decay(int(0.08 * HZ), 0.03))
    return finish(x, 0.5)


def nes_slide():
    dur = 0.30
    n = int(dur * HZ)
    t = t_axis(n)
    y = biquad(noise(n), "bp", 1500, 0.9)
    y2 = biquad(noise(n), "bp", 2800, 1.4)
    sweep = np.clip(t / dur, 0, 1)
    mix = y * (1 - 0.6 * sweep) + y2 * (0.3 + 0.5 * sweep)
    env = np.minimum(1, t / 0.04) * np.minimum(1, (dur - t) / 0.12)
    rub = 0.75 + 0.25 * np.sin(2 * np.pi * 62 * t)
    return finish(mix * env * env * rub, 0.30)


def nes_click():
    n = int(0.34 * HZ)
    x = np.zeros(n)
    x += at(n, 0.020, tick(0.02, 2400, 0.0016, 1.0))
    x += at(n, 0.020, ping(0.06, 2100, 9, 0.007, 0.85))
    x += at(n, 0.056, ping(0.12, 640, 4, 0.016, 0.80))
    x += at(n, 0.056, thump(0.14, 260, 140, 0.035, 0.55))
    x += at(n, 0.058, tick(0.01, 3000, 0.002, 0.35))
    x += at(n, 0.020, ping(0.3, 3600, 40, 0.06, 0.16))
    x += at(n, 0.056, ping(0.3, 5200, 55, 0.07, 0.10))
    return finish(x, 0.62)


def nes_pop():
    n = int(0.30 * HZ)
    x = np.zeros(n)
    x += at(n, 0.015, tick(0.015, 2000, 0.002, 0.8))
    x += at(n, 0.015, ping(0.08, 1250, 5, 0.012, 0.7))
    t = t_axis(int(0.2 * HZ))
    boing = np.sin(2 * np.pi * (320 + 220 * np.exp(-t / 0.03)) * t) * np.exp(-t / 0.07)
    x += at(n, 0.025, 0.35 * boing)
    x += at(n, 0.030, thump(0.12, 180, 90, 0.03, 0.4))
    return finish(x, 0.55)


def psx_snap():
    n = int(0.26 * HZ)
    x = np.zeros(n)
    x += at(n, 0.012, tick(0.012, 3000, 0.0015, 0.9))
    x += at(n, 0.012, ping(0.05, 2900, 6, 0.005, 0.8))
    x += at(n, 0.014, ping(0.1, 420, 3, 0.012, 0.5))
    x += at(n, 0.012, ping(0.25, 4300, 45, 0.05, 0.16))
    x += at(n, 0.014, thump(0.08, 150, 100, 0.02, 0.3))
    return finish(x, 0.5)


def psx_spin(rising=True):
    dur = 0.60
    n = int(dur * HZ)
    t = t_axis(n)
    k = t / dur
    sweep = k**1.6 if rising else 1 - k**0.7
    f = 90 + 430 * sweep
    ph = 2 * np.pi * np.cumsum(f) / HZ
    tone = np.sin(ph) + 0.4 * np.sin(2 * ph) + 0.15 * np.sin(3 * ph)
    hiss = biquad(noise(n), "bp", 900, 0.8) * (0.4 + 0.9 * sweep)
    mix = 0.55 * tone + 0.6 * hiss
    if rising:
        env = np.minimum(1, t / 0.05) * (0.25 + 0.75 * k) * np.minimum(1, (dur - t) / 0.10)
    else:
        env = np.minimum(1, t / 0.02) * (1 - k) ** 0.8 * np.minimum(1, (dur - t) / 0.12)
    return finish(mix * env, 0.34)


def psx_thunk():
    n = int(0.36 * HZ)
    x = np.zeros(n)
    x += at(n, 0.030, thump(0.3, 120, 52, 0.09, 1.0))
    x += at(n, 0.030, ping(0.1, 700, 1.8, 0.018, 0.45))
    x += at(n, 0.030, tick(0.01, 1800, 0.003, 0.25))
    x += at(n, 0.062, ping(0.06, 2100, 7, 0.008, 0.18))
    x += at(n, 0.034, bell(0.25, 168, 0.08, 0.28))
    return finish(x, 0.52)


SOUNDS = {
    "snes_insert": snes_insert,
    "snes_eject": snes_eject,
    "nes_slide": nes_slide,
    "nes_click": nes_click,
    "nes_pop": nes_pop,
    "psx_snap": psx_snap,
    "psx_spin": psx_spin,
    "psx_spin_down": lambda: psx_spin(False),
    "psx_thunk": psx_thunk,
}


def report(name, pcm):
    x = pcm.astype(np.float64) / 32768
    peak_at = np.argmax(np.abs(x)) / HZ
    spec = np.abs(np.fft.rfft(x))
    freq = np.fft.rfftfreq(len(x), 1 / HZ)
    centroid = (spec * freq).sum() / spec.sum()
    print(
        f"{name:14s} {len(x) / HZ:5.3f}s  peak {np.abs(x).max():.3f} at {peak_at:.3f}s  "
        f"dc {x.mean():+.5f}  centroid {centroid:6.0f} Hz  tail {np.abs(x[-96:]).max():.4f}  "
        f"{len(pcm) * 2} bytes"
    )


def main():
    for name, make in SOUNDS.items():
        pcm = make()
        with open(os.path.join(OUT, f"{name}.pcm"), "wb") as f:
            f.write(pcm.tobytes())
        if "--check" in sys.argv:
            report(name, pcm)


if __name__ == "__main__":
    main()
