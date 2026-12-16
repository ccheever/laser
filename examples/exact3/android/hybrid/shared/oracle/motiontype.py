"""Use the private Motion declaration unchanged in the consuming unit."""
from pathlib import Path
import sys


def declaration(root, kind):
    types = (root / "motion/vendor/motion/types.lsrk").read_text()
    name = {"commits":"MotionGestureCommit", "haptics":"MotionHapticCue"}[kind]
    start = types.index("record "+name+":")
    return types[start:types.index("\n\n",start)] + "\n"


if __name__ == "__main__":
    print(declaration(Path(__file__).resolve().parents[2], sys.argv[1]))
