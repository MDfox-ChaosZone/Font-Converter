"""Regenerate the CPUI Web interface font from the Noto Sans SC variable TTF."""

import argparse
from pathlib import Path

from fontTools import subset
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont

APP = Path(__file__).resolve().parents[1] / "app"


def build(source):
    chars = {
        *range(32, 0x300),
        *range(0x2000, 0x2100),
        *range(0x3000, 0x3040),
        *range(0xFF00, 0xFF60),
    }
    for lead in range(0xA1, 0xF8):
        for trail in range(0xA1, 0xFF):
            chars.update(map(ord, bytes((lead, trail)).decode("gb2312", "ignore")))
    for path in (APP / "src").glob("*.rs"):
        chars.update(map(ord, path.read_text(encoding="utf-8")))
    options = subset.Options()
    options.hinting = False
    subsetter = subset.Subsetter(options=options)
    subsetter.populate(unicodes=chars)
    with TTFont(source) as font:
        if (
            not (font["name"].getDebugName(1) or "").startswith("Noto Sans SC")
            or "fvar" not in font
        ):
            raise ValueError("Expected the variable Noto Sans SC font")
        subsetter.subset(font)
        instantiateVariableFont(font, {"wght": 425}, inplace=True)
        font.save(APP / "assets/ui.ttf")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    build(parser.parse_args().source)
