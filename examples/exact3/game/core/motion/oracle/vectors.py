"""Compact pinned readout. Full row-by-row vectors live in the run directory."""
import hashlib
from pathlib import Path
import struct


def frames():
    result = ["trace,before,after,staged,work,storage,has_end,end,tick,moving,running,rows_sha256"]
    for path in sorted(Path().glob("bell_*.bin")):
        data = path.read_bytes()
        offset = 0
        while offset < len(data):
            frame = struct.unpack_from("<10I", data, offset)
            start = offset + 40
            offset = start + 16 * frame[2] + 8 * frame[-1]
            digest = hashlib.sha256(data[start:offset]).hexdigest()
            result.append(",".join([path.stem, *map(str, frame), digest]))
        assert offset == len(data)
    return "\n".join(result) + "\n"


if __name__ == "__main__":
    print(frames(), end="")
