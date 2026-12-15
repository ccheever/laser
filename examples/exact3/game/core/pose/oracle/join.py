"""Join the checked-in private sources, including when kmutate copies only pose."""
from pathlib import Path
import os
import sys

pose = Path(__file__).resolve().parents[1]
core = Path(os.environ.get("POSE_SHARED", pose.parent)) if os.environ.get("KMUTATE_ROOT") else pose.parent


def entries(group):
    return [group / s for s in (group / "join").read_text().splitlines() if s]


def joined(mode):
    if mode == "world":
        files = [core / f for f in (core / "base/join").read_text().splitlines() if f]
        files += entries(core / "world")
    else:
        files = [core / "types.lsrk", core / "vendor/game/data/text.lsrk",
                 core / "vendor/game/data/digest.lsrk"]
    files += entries(pose)
    if mode in ("world", "replay"):
        files.append(pose / "oracle/replay.lsrk")
    if mode == "world":
        files.append(pose / "oracle/world.lsrk")
    return b"".join(f.read_bytes() for f in files)


if __name__ == "__main__":
    sys.stdout.buffer.write(joined(sys.argv[1]))
