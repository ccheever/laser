from pathlib import Path
import struct
from collections import defaultdict


def implementation():
    root = Path(__file__).resolve().parents[1]
    fragments = (root / "join.txt").read_text().splitlines()
    base = (root / "../vendor/base/004/text.lsrk").read_text()
    chunks = [(root / "../types.lsrk").read_text(), base[base.index("pub fn base_scalar("):base.index("// Case data")]]
    for path in fragments:
        if path != "owner.lsrk":
            chunks.append("\n".join(line for line in (root / path).read_text().splitlines()
                                    if not line.startswith('from "types.lsrk" import ')))
    return "\n".join(chunks) + "\n"


def tests(data):
    traces = defaultdict(bytearray)
    for line in data.splitlines():
        name, op, key, payload, arg, status, result = line.split("\t")
        key = bytes.fromhex(key)
        payload, arg, result = ([int(x) for x in v.split(",") if x != "-"] for v in [payload, arg, result])
        assert len(payload) <= 48 and len(arg) <= 10 and len(result) <= 10
        frame = traces[name]
        frame.extend([int(op), len(key), len(payload), len(arg), int(status), len(result)])
        frame.extend(key)
        for word in payload + arg + result:
            frame.extend(struct.pack("<Q", word))
    code = Path("oracle/replay.lsrk").read_text()
    for name, sequence in traces.items():
        literal = "".join(f"\\x{b:02x}" for b in sequence)
        code += f'\npub fn test_cp_session_{name}() -> u32:\n\tfacets no_gc, fuel\n\treturn cp_session_replay(b"{literal}")\n'
    return code + Path("oracle/private.lsrk").read_text(), len(traces)
