"""Report symbol extents and hash the corresponding contiguous linked words."""
import csv
from hashlib import sha256
from pathlib import Path
import re
import subprocess
import sys

def text_section(exe):
    headers = subprocess.check_output(["llvm-objdump","--macho","--private-headers",exe], text=True)
    found = re.findall(r"sectname __text\s+segname __TEXT\s+addr (0x\w+)\s+size (0x\w+)\s+offset (\d+)",headers)
    if len(found)!=1:
        raise ValueError("expected one Darwin text section")
    addr,size,offset = found[0]
    return int(addr,16),int(size,16),int(offset)


def inspect(exe, positions, expected=None, rows=(), out=sys.stdout):
    base,size,offset = text_section(exe)
    targets = {"_"+r+"_make":positions["_"+r] for r in rows}
    if expected and not expected.keys() <= positions.keys():
        raise ValueError("missing requested symbol")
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
        if pc<base or pc+len(words)>base+size:
            raise ValueError(name+" outside text")
        off = offset+pc-base
        if not words or data[off:off+len(words)] != words:
            raise ValueError("expected Darwin arm64 text at "+addr)
        if name == "_expert_make" and not re.search(r"\bbl\s+\S+ <_ScaleARGBRowDown2Box_NEON>", body):
            raise ValueError("expert row missing")
        if expected and name in expected and expected[name]!=words:
            raise ValueError(name+" wrong linked body or extent")
        if name in targets:
            # This Clang build unrolls all four levels. Independently
            # recover the destinations of every direct BL from the words.
            calls = []
            for i in range(0,len(words),4):
                w = int.from_bytes(words[i:i+4],"little")
                if w >> 26 == 0x25:
                    disp = (w & 0x3ffffff) - ((w & 0x2000000)<<1)
                    calls.append(pc+i+4*disp)
            if calls != [targets[name]]*4:
                raise ValueError(name+" unexpected row calls")
        print(exe.name, name, hex(pc), len(words), sha256(words).hexdigest(), sep=",", file=out)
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
