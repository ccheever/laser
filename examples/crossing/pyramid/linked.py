"""Report symbol extents and hash the corresponding contiguous linked words."""
import csv
from hashlib import sha256
from pathlib import Path
import re
import subprocess
import sys

def inspect(exe, positions):
    text = subprocess.check_output(["llvm-objdump", "-d", exe], text=True)
    data = exe.read_bytes()
    blocks = re.split(r"(?m)^([0-9a-f]+) <([^>]+)>:\n", text)
    for addr, name, body in zip(blocks[1::3], blocks[2::3], blocks[3::3]):
        if name not in positions:
            continue
        pc = int(addr, 16)
        if pc != positions[name]:
            raise ValueError(name)
        words = bytearray()
        for a, w in re.findall(r"(?m)^([0-9a-f]+): ([0-9a-f]{8})\s", body):
            if int(a, 16) != pc+len(words):
                raise ValueError(a)
            words.extend(int(w, 16).to_bytes(4, "little"))
        off = pc-0x100000000
        if not words or data[off:off+len(words)] != words:
            raise ValueError("expected Darwin arm64 text at "+addr)
        if name == "_expert_make" and not re.search(r"\bbl\s+\S+ <_ScaleARGBRowDown2Box_NEON>", body):
            raise ValueError("expert row missing")
        print(exe.name, name, hex(pc), len(words), sha256(words).hexdigest(), sep=",")
        del positions[name]
    if positions:
        raise ValueError(positions)


if __name__ == "__main__":
    root = Path(sys.argv[1])
    print("exe,symbol,address,bytes,sha256")
    with (root/"positions.csv").open() as f:
        for row in csv.DictReader(f):
            exe = root / (row.pop("order")+row.pop("link"))
            inspect(exe, {n:int(p,16) for n,p in row.items()})
