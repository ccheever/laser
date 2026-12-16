"""Use the private Motion declaration unchanged in the consuming unit."""
from pathlib import Path
import sys


def declaration(root, kind, standalone=False):
    types = (root / "motion/vendor/motion/types.lsrk").read_text()
    name = {"commits":"MotionGestureCommit", "haptics":"MotionHapticCue"}[kind]
    start = types.index("record "+name+":")
    text=types[start:types.index("\n\n",start)] + "\n"
    if kind=="haptics" and standalone:
        text+=queue(root)
    return text


def queue(root):
    body=(root/"motion/gestures.lsrk").read_text()
    return body[body.index("@export_abi\npub fn ah_gestures_record("):]



if __name__ == "__main__":
    print(declaration(Path(__file__).resolve().parents[2], sys.argv[1], True))
