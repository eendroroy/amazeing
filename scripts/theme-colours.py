#!/usr/bin/env python3
"""Derives every built-in theme's colours from one formula, in OKLCH.

Usage: scripts/theme-colours.py [--write] [THEME...]

The formula, in short:
- Large areas (background, walls, passages, visited cells, perimeter) are near-neutral: a theme's own tint at low
  chroma, so the marks on them stand out (saturated marks on a desaturated ground).
- Marks share one lightness and one chroma per family, so they read as one set, and differ by hue; each theme keeps
  the hues of its own identity (its path, ends, search, mud and water).
- The snake and the food take the two hues furthest from the path, the search and the passages, across the wheel
  from each other. The body, pale, fades into a vivid tail a turn further round the wheel; the head stands apart
  from both.
- Every colour is placed in order, as close to its target lightness and chroma as the contrast rules allow
  (the same rules `src/gui/themes.rs` checks; they are repeated here).

Without --write it prints each theme's colours and any rule it could not meet.
"""

import math
import os
import re
import sys

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
THEMES = os.path.join(ROOT, "assets", "theme")

# ---- colour maths ---------------------------------------------------------------------------------------------


def _lin(v):
    v /= 255
    return v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4


def _rgb(c):
    return (c >> 16) & 255, (c >> 8) & 255, c & 255


def luminance(c):
    r, g, b = map(_lin, _rgb(c))
    return 0.2126 * r + 0.7152 * g + 0.0722 * b


def contrast(a, b):
    a, b = luminance(a), luminance(b)
    return (max(a, b) + 0.05) / (min(a, b) + 0.05)


_LAB = {}


def oklab(c):
    if c in _LAB:
        return _LAB[c]
    r, g, b = map(_lin, _rgb(c))
    l = 0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b
    m = 0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b
    s = 0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b
    l, m, s = (math.copysign(abs(x) ** (1 / 3), x) for x in (l, m, s))
    lab = (
        0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s,
        1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s,
        0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s,
    )
    _LAB[c] = lab
    return lab


def apart(a, b):
    return math.dist(oklab(a), oklab(b))


def chroma(c):
    _, a, b = oklab(c)
    return math.hypot(a, b)


def hue(c):
    _, a, b = oklab(c)
    return math.degrees(math.atan2(b, a)) % 360


def oklch(L, C, h):
    """The sRGB colour, or None when it is out of gamut."""
    a, b = C * math.cos(math.radians(h)), C * math.sin(math.radians(h))
    l = (L + 0.3963377774 * a + 0.2158037573 * b) ** 3
    m = (L - 0.1055613458 * a - 0.0638541728 * b) ** 3
    s = (L - 0.0894841775 * a - 1.2914855480 * b) ** 3
    out = 0
    for v in (
        4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
        -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
        -0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s,
    ):
        if v < -1e-4 or v > 1 + 1e-4:
            return None
        v = min(max(v, 0.0), 1.0)
        v = v * 12.92 if v <= 0.0031308 else 1.055 * v ** (1 / 2.4) - 0.055
        out = out << 8 | round(v * 255)
    return out


def hue_gap(a, b):
    d = abs(a - b) % 360
    return min(d, 360 - d)


# ---- the rules of src/gui/themes.rs ----------------------------------------------------------------------------

KEYS = [
    "bg", "block", "open", "visiting", "visiting_peak", "path", "source", "destination", "traversed", "perimeter",
    "mud", "water", "heat_low", "heat_high", "snake_head", "snake_body", "snake_tail", "food",
]
LARGE = ["bg", "open", "block", "traversed", "perimeter"]
MARKS = [k for k in KEYS if k not in LARGE]

RATIO = [  # a, b, at least
    ("open", "block", 5.5), ("open", "bg", 1.2), ("perimeter", "bg", 3.0), ("traversed", "block", 1.5),
    ("traversed", "open", 1.5), ("visiting", "open", 1.8), ("visiting", "block", 3.0),
    ("visiting_peak", "open", 3.0), ("visiting_peak", "traversed", 2.0), ("visiting_peak", "visiting", 1.6),
    ("path", "traversed", 2.0), ("mud", "open", 1.25), ("water", "open", 1.25), ("mud", "block", 3.0),
    ("water", "block", 3.0), ("heat_low", "block", 2.5), ("heat_high", "heat_low", 3.0),
    ("snake_head", "block", 2.0), ("snake_body", "block", 2.0), ("snake_tail", "block", 2.0),
    ("food", "block", 2.0),
    # Race overlays paint the search, the path and the peak over passages (src/gui/canvas/tests.rs).
    ("path", "block", 1.4), ("path", "open", 1.4),
]
APART = [  # a, b, at least this far in OKLab
    ("visiting_peak", "visiting", 0.15), ("visiting", "open", 0.1), ("visiting", "path", 0.1),
    ("visiting", "source", 0.1), ("visiting", "destination", 0.1), ("visiting_peak", "path", 0.15),
    ("source", "destination", 0.15), ("mud", "open", 0.1), ("water", "open", 0.1), ("mud", "water", 0.15),
    ("snake_head", "path", 0.1), ("snake_body", "path", 0.1), ("food", "path", 0.1),
    ("snake_head", "snake_body", 0.1), ("food", "snake_head", 0.1), ("food", "snake_body", 0.1),
    ("snake_tail", "path", 0.1), ("snake_head", "snake_tail", 0.1), ("food", "snake_tail", 0.1),
]
EITHER = [  # a, b, ratio, or this far apart
    ("path", "open", 2.5, 0.2), ("source", "open", 2.0, 0.2), ("destination", "open", 2.0, 0.2),
    ("visiting_peak", "block", 2.0, 0.25), ("visiting_peak", "source", 1.5, 0.2),
    ("visiting_peak", "destination", 1.5, 0.2), ("snake_head", "open", 2.0, 0.2), ("snake_body", "open", 2.0, 0.2),
    ("snake_tail", "open", 2.0, 0.2),
    ("food", "open", 2.0, 0.2),
]
MAX_CHROMA = {k: 0.12 for k in LARGE} | {k: 0.20 for k in MARKS if k != "visiting_peak"}
# Placed after the colours they are measured against, so each rule is checked as soon as both ends are known.
ORDER = [
    "bg", "block", "visiting_peak", "open", "visiting", "traversed", "perimeter", "path", "source", "destination",
    "mud", "water", "heat_low", "heat_high", "snake_head", "snake_body", "snake_tail", "food",
]
# Margins over the rules, so a theme does not sit on their edge.
MARGIN_RATIO, MARGIN_APART = 1.0, 0.005


# Wishes past the rules: tried first, dropped for a colour that cannot meet them.
GOALS = [("snake_body", "snake_tail", 0.12)]


def failures(colours, light, strict=False, goals=False):
    """The rules broken by the colours placed so far."""
    mr, ma = (MARGIN_RATIO, MARGIN_APART) if strict else (1.0, 0.0)
    out = []
    has = colours.__contains__
    for a, b, least in RATIO:
        if has(a) and has(b) and contrast(colours[a], colours[b]) < least * mr:
            out.append(f"{a}/{b} {contrast(colours[a], colours[b]):.2f} < {least}")
    for a, b, least in APART + (GOALS if goals else []):
        if has(a) and has(b) and apart(colours[a], colours[b]) < least + ma:
            out.append(f"{a}~{b} {apart(colours[a], colours[b]):.3f} < {least}")
    for a, b, ratio, far in EITHER:
        if has(a) and has(b):
            if contrast(colours[a], colours[b]) < ratio * mr and apart(colours[a], colours[b]) < far + ma:
                out.append(f"{a}/{b} {contrast(colours[a], colours[b]):.2f} < {ratio} and close")
    for k, most in MAX_CHROMA.items():
        if has(k) and chroma(colours[k]) > most:
            out.append(f"{k} chroma {chroma(colours[k]):.3f}")
    if has("bg") and not light and luminance(colours["bg"]) > 0.006:
        out.append("bg luminance")
    if has("block"):
        if luminance(colours["block"]) > (0.15 if light else 0.02):
            out.append("block luminance")
        if not light and has("bg") and contrast(colours["block"], colours["bg"]) < 1.2 * mr:
            out.append("block/bg")
    if has("open") and light and luminance(colours["open"]) < 0.75:
        out.append("open luminance")
    if has("open") and has("block") and contrast(colours["open"], colours["block"]) > 15.0:
        out.append("open/block ceiling")
    large = [oklab(colours[k])[0] for k in LARGE if has(k)]
    if large and (min(large) < 0.20 if light else max(large) > 0.90):
        out.append("large lightness")
    return out


# ---- the families ----------------------------------------------------------------------------------------------

# Target lightness of each colour, by family. Marks share one lightness, apart from the ones whose rules pull them
# away from it (the newest cells, the heatmap's ends, mud and water, which tint the passages).
NIGHT = dict(bg=0.09, block=0.22, open=0.645, traversed=0.41, perimeter=0.58, visiting=0.84, visiting_peak=1.0,
             path=0.84, source=0.84, destination=0.84, mud=0.55, water=0.55, heat_low=0.52, heat_high=0.86,
             snake_head=0.78, snake_body=0.93, snake_tail=0.80, food=0.80)
CONTRAST = dict(bg=0.15, block=0.25, open=0.90, traversed=0.75, perimeter=0.70, visiting=0.70, visiting_peak=0.52,
                path=0.52, source=0.64, destination=0.72, mud=0.60, water=0.60, heat_low=0.54, heat_high=0.92,
                snake_head=0.46, snake_body=0.60, snake_tail=0.38, food=0.50)
NEON = dict(NIGHT, open=0.66, traversed=0.37, perimeter=0.88, visiting=0.82, path=0.88, source=0.86,
            destination=0.80, snake_head=0.82, snake_body=0.95, snake_tail=0.80, food=0.84)
LIGHT = dict(bg=0.86, block=0.25, open=0.97, traversed=0.81, perimeter=0.46, visiting=0.68, visiting_peak=0.46,
             path=0.50, source=0.54, destination=0.54, mud=0.68, water=0.70, heat_low=0.88, heat_high=0.50,
             snake_head=0.44, snake_body=0.58, snake_tail=0.36, food=0.52)
SINGLE = dict(CONTRAST, visiting=0.68, visiting_peak=0.44, path=0.34, source=0.58, destination=0.26, traversed=0.62,
              perimeter=0.69, mud=0.81, water=0.58, heat_low=0.52, heat_high=0.97, snake_head=0.44,
              snake_body=0.62, snake_tail=0.30, food=0.50)

# family, mark chroma, ground chroma
FAMILY = {
    "twilight-aurora": ("night", 0.13, 0.045), "ocean-night": ("night", 0.13, 0.045),
    "ember-night": ("night", 0.13, 0.045), "parchment-night": ("night", 0.12, 0.025),
    "sage-night": ("night", 0.11, 0.03), "mocha-pastel": ("night", 0.10, 0.045),
    "rose-dusk": ("night", 0.12, 0.02), "wave-ink": ("night", 0.12, 0.025), "city-night": ("night", 0.14, 0.05),
    "evergreen-night": ("night", 0.11, 0.025), "fjord": ("night", 0.10, 0.045), "safe-night": ("night", 0.13, 0.03),
    "high-contrast": ("contrast", 0.15, 0.0), "contrast-ember": ("contrast", 0.18, 0.0),
    "contrast-aurora": ("contrast", 0.18, 0.012), "contrast-neon": ("neon", 0.19, 0.0),
    "ink-night": ("night", 0.07, 0.0), "slate-ink": ("night", 0.07, 0.015), "kaleido-night": ("night", 0.09, 0.005),
    "paper-day": ("light", 0.16, 0.012), "linen-day": ("light", 0.17, 0.012),
    "grayscale": ("single", 0.0, 0.0),
}
for _name in ("red", "green", "blue", "yellow", "orange", "cyan", "purple", "pink"):
    FAMILY[f"{_name}-biased"] = ("single", 0.14, 0.03)
TARGETS = {"night": NIGHT, "contrast": CONTRAST, "neon": NEON, "light": LIGHT, "single": SINGLE}
# Colours that keep a low chroma whatever the family: the ground, and the newest cells, which glow nearly white.
GROUND = {"bg": 0.4, "block": 0.7, "open": 1.0, "traversed": 1.0, "perimeter": 1.0}
SOFT = {"visiting_peak": 0.03, "heat_low": None, "heat_high": None, "mud": None, "water": None}


def load(path):
    text = open(path).read()
    old = {k[6:]: int(v, 16) for k, v in re.findall(r"^(color_\w+)\s*=\s*(0x[0-9a-fA-F]+)", text, re.M)}
    old.setdefault("snake_tail", old["snake_body"])
    return old


def snake_hues(old):
    """The two hues furthest from both the path and the passages: the snake takes one, the food the other, so
    they face each other across the wheel. The body keeps the head's hue, paler toward the tail."""
    taken = [hue(old["path"]), hue(old["visiting"])] + ([hue(old["open"])] if chroma(old["open"]) > 0.01 else [])
    def gap(h):
        return min(hue_gap(h, t) for t in taken)
    first = max(range(0, 360, 5), key=gap)
    second = max((h for h in range(0, 360, 5) if hue_gap(h, first) >= 90), key=gap)
    # The snake takes the cooler of the two, for calm motion over warm food; ties go to the first.
    head, food = sorted((first, second), key=lambda h: hue_gap(h, 230))
    # Body and tail turn away from the food, so the snake reads as head, then a body fading to its tail.
    turn = 1 if hue_gap(head + 50, food) > hue_gap(head - 50, food) else -1
    return head, (head + turn * 50) % 360, (head + turn * 95) % 360, food


def targets(name, old):
    family, mark_c, ground_c = FAMILY[name]
    lightness = TARGETS[family]
    hues = {k: hue(v) for k, v in old.items()}
    # Neutral ground: every large area takes the passages' hue.
    for k in LARGE:
        hues[k] = hues["open"]
    if family == "single" and name != "grayscale":
        theme_hue = hue(old["block"]) if chroma(old["block"]) > 0.03 else hues["open"]
        hues = {k: theme_hue for k in KEYS}
    else:
        hues["snake_head"], hues["snake_body"], hues["snake_tail"], hues["food"] = snake_hues(old)
    if name == "safe-night":
        # Red-green safe: blue and orange snake, yellow food.
        hues["snake_head"], hues["snake_body"], hues["snake_tail"], hues["food"] = 250, 215, 285, 85
    out = {}
    for k in KEYS:
        if k in GROUND:
            c = ground_c * GROUND[k]
        elif k == "visiting_peak":
            c = 0.0 if family in ("night", "neon") else mark_c
        elif k in ("mud", "water", "heat_low", "heat_high"):
            c = mark_c * 0.8
        elif k == "snake_head":
            c = min(mark_c + 0.03, 0.19)
        elif k == "snake_body":
            c = mark_c * 0.5
        elif k == "snake_tail":
            c = min(mark_c + 0.03, 0.19)
        else:
            c = mark_c
        if family == "single" and k not in GROUND:
            c = chroma(old[k])  # single-hue themes tell their marks apart by lightness and chroma, as before
        out[k] = (lightness[k], c, hues[k])
    return family, out


def place(colours, k, want, family, light, goals):
    """The colour for `k` nearest its target that keeps every rule with the colours already placed."""
    L0, C0, h0 = want
    best = None
    # Marks may turn a little on the wheel before they give up lightness or chroma.
    turns = [0] if k in GROUND or family == "single" else [0, 5, -5, 10, -10, 15, -15, 20, -20]
    for turn in turns:
        h = (h0 + turn) % 360
        for dl in range(0, 101):
            cost_l = dl * 0.005 + abs(turn) * 0.002
            if best and cost_l >= best[0]:
                break
            for L in {L0 - dl * 0.005, L0 + dl * 0.005}:
                if not 0.0 <= L <= 1.0:
                    continue
                c = C0
                while c >= 0:
                    cost = cost_l + 1.5 * (C0 - c)
                    if best and cost >= best[0]:
                        break
                    col = oklch(L, c, h)
                    if col is not None and not failures({**colours, k: col}, light, strict=True, goals=goals):
                        best = (cost, col)
                        break
                    c = round(c - 0.005, 3)
    return best[1] if best else None


def solve(name, old):
    family, want = targets(name, old)
    light = family == "light"
    colours = {}
    order = ORDER
    if family == "single":
        # One hue leaves only lightness, so the path claims its place before the newest cells do.
        order = ["bg", "block", "open", "path"] + [k for k in ORDER if k not in ("bg", "block", "open", "path")]
        # Food before the body and tail, which may sit near each other when lightness runs short.
        order = [k for k in order if k not in ("snake_body", "snake_tail")] + ["snake_body", "snake_tail"]
    for k in order:
        colour = place(colours, k, want[k], family, light, True) or place(colours, k, want[k], family, light, False)
        if colour is None:
            colour = old[k]
            print(f"  {name}: no {k} meets the rules; kept the old one", file=sys.stderr)
        colours[k] = colour
    return colours


def write(path, colours):
    text = open(path).read()
    for k, v in colours.items():
        text, n = re.subn(rf"^color_{k}\s*=\s*0x[0-9a-fA-F]+", f"color_{k} = 0x{v:06x}", text, flags=re.M)
        if n == 0 and k == "snake_tail":
            text, n = re.subn(r"^(color_snake_body\s*=.*)$", rf"\1\ncolor_snake_tail = 0x{v:06x}", text, flags=re.M)
        assert n == 1, (path, k)
    open(path, "w").write(text)


def main():
    args = sys.argv[1:]
    save = "--write" in args
    only = [a for a in args if not a.startswith("--")]
    for file in sorted(os.listdir(THEMES)):
        name = file[:-5]
        if not file.endswith(".toml") or (only and name not in only):
            continue
        path = os.path.join(THEMES, file)
        colours = solve(name, load(path))
        broken = failures(colours, FAMILY[name][0] == "light")
        print(f"{name:16} " + " ".join(f"{k}={v:06x}" for k, v in colours.items()) + (f"  BROKEN {broken}" if broken else ""))
        if save:
            write(path, colours)


if __name__ == "__main__":
    main()
