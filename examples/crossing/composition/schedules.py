"""Reuse the frozen triples controls. 'fused' now means four lanes, 'short' sixteen."""
from pathlib import Path
import sys
import re

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "triples"))
import replay


def worker(width):
    header = (replay.HERE / "fused/patch.lsrk").read_text().split("  var sum")[0]
    code = [header.rstrip()]
    sums = [f"s{i}" for i in range(width)]
    code.extend(f"  var {s}:u64=0" for s in sums)
    code.extend(["  var i:u32=0", f"  while a.len-i>={width} and b.len-i>={width}:",
                 "    invariant i<=a.len", "    invariant i<=b.len"])
    for j in range(0, width, 4):
        code.append(f"    let j{j}=i+{j}")
        for src in "ab":
            names = ",".join(src + str(i) for i in range(j, j+4))
            code.append(f"    let [{names}]={src}[j{j}..+4]")
        for i in range(j, j+4):
            code.append(f"    s{i}=s{i}+%as_u64(a{i})*%as_u64(b{i})")
    code.extend([f"    i=i+{width}", "  var sum=" + "+%".join(sums),
                 "  for k in i..<a.len:", "    sum=sum+%as_u64(a[k])*%as_u64(b[k])",
                 "  return sum"])
    return "\n".join(code)+"\n"


def resolve(name, symbols, data, relocs):
    # The unmeasured pointer entry calls plain once. The two measured
    # value entries still require exact text, with no relocations.
    assert name in ("short", "fused")
    rows = relocs.split("RELOCATION RECORDS FOR [__text]:\n")[1].split("\n\n")[0]
    _, row = rows.splitlines()
    match = re.fullmatch(r"([0-9a-f]+)\s+ARM64_RELOC_BRANCH26\s+_" + name + "_plain", row)
    off = int(match[1], 16)
    assert symbols[f"_{name}_score"] <= off < symbols[f"_{name}_value_score"]
    assert int.from_bytes(data[off:off+4], "little") == 0x94000000
    delta = symbols[f"_{name}_plain"] - off
    assert -(1<<27) <= delta < (1<<27) and delta % 4 == 0
    call = 0x94000000 | ((delta // 4) & 0x3ffffff)
    return data[:off] + call.to_bytes(4, "little") + data[off+4:]


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("run with assertions")
    root = Path(sys.argv[2]).resolve()
    for slot, width in (("fused", 4), ("short", 16)):
        path = root.parent / f"width{width}"
        if sys.argv[1] == "build":
            path.mkdir()
            (path / "client.lsrk").write_bytes((replay.HERE / "fused/client.lsrk").read_bytes())
            (path / "patch.lsrk").write_text(worker(width))
        replay.K[slot] = path
    {"build":replay.build, "prepare":lambda d: replay.prepare(d, resolve), "measure":replay.measure,
     "report":replay.report}[sys.argv[1]](root)
