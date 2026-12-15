"""Pack all fields of CoreSession::slot_image, checking its Debug syntax."""
from pathlib import Path
import re
import struct

OPTION = r"(None|Some\(\d+\))"
HEADS = re.compile(
    r"heads Heads \{ next: (\d+), issued: (\d+), released_mounts: (\d+), "
    rf"free: {OPTION}, first: {OPTION}, last: {OPTION} \}}"
)
ROW = re.compile(
    r"slot (\d+) Meta \{ generation: (\d+), mount: (\d+), number: (\d+), "
    r"released_mount: (\d+), membership: (.+) \}"
)
FREE = re.compile(rf"Free\({OPTION}\)")
WAITING = re.compile(r"Waiting \{ epoch: (\d+), next: " + OPTION + r" \}")


def link(text):
    return 65536 if text == "None" else int(text[5:-1])


def member(text):
    if text in ("Retired", "Live"):
        return int(text == "Live"), 65536, 0
    if free := FREE.fullmatch(text):
        return 2, link(free[1]), 0
    waiting = WAITING.fullmatch(text)
    assert waiting, text
    return 3, link(waiting[2]), int(waiting[1])


def pack(path):
    images = bytearray()
    steps = []
    total = 0
    for chunk in path.read_text().split("step ")[1:]:
        step, heads, *rows = chunk.splitlines()
        steps.append(int(step))
        match = HEADS.fullmatch(heads)
        assert match, heads
        fields = match.groups()
        images.extend(struct.pack("<8I", int(step), len(rows),
                                  *map(int, fields[:3]), *map(link, fields[3:])))
        for slot, line in enumerate(rows):
            match = ROW.fullmatch(line)
            assert match and int(match[1]) == slot, line
            images.extend(struct.pack("<6IQ", *map(int, match.groups()[1:5]), *member(match[6])))
        total += len(rows)
    assert steps == sorted(set(steps)) and len(steps) == 39 and steps[-1] == 654
    print(f"Rust slot images {len(steps)} snapshots, {total} rows")
    return images


if __name__ == "__main__":
    Path("slot_images.bin").write_bytes(pack(Path("slot_images.txt")))
