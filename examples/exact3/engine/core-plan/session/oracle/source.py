from pathlib import Path
import struct
from collections import defaultdict


def instruction():
    root = Path(__file__).resolve().parents[2] / "vendor/engine/core-eval"
    wire = (root / "wire.lsrk").read_text()
    constants = [line for line in (root / "strings.lsrk").read_text().splitlines()
                 if line.startswith(("const CE_BAD:", "const CE_SPACE:"))]
    assert len(constants) == 2 and wire.startswith("const CE_WIDTH:")
    return "\n".join(constants + [wire.splitlines()[0], wire[wire.index("pub fn ce_instruction("):wire.index("fn ce_failure(")]])


def implementation():
    root = Path(__file__).resolve().parents[1]
    fragments = (root / "join.txt").read_text().splitlines()
    base = (root / "../vendor/base/004/text.lsrk").read_text()
    chunks = [(root / "../types.lsrk").read_text(), base[base.index("pub fn base_scalar("):base.index("// Case data")]]
    chunks.append(instruction())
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
    import sys
    sys.path.insert(0, str(Path("../oracle").resolve()))
    from owner_replay import native_fields
    code = native_fields(Path("oracle/replay.lsrk").read_text(), "owner.lsrk",
                         "cp_session_send", {"s": "cp_session_empty"})
    for name, sequence in traces.items():
        literal = "".join(f"\\x{b:02x}" for b in sequence)
        code += f'\npub fn test_cp_session_{name}() -> u32:\n\tfacets no_gc, fuel\n\treturn cp_session_replay(b"{literal}")\n'
    return code + Path("oracle/private.lsrk").read_text(), len(traces)


def portable(data):
    # Scalar projection of the same launches and modal requests. There
    # is no arena in the standalone wasm module.
    source = Path("clock.lsrk").read_text() + Path("turns.lsrk").read_text()
    lines = ["pub fn test_cp_portable() -> bool:", "\tfacets no_gc, fuel",
             "\tvar msg: FixedArray[u64,10]=fixed_new()"]
    mounted = {}
    count = 0
    for row in data.splitlines():
        name, op, _, _, args, status, result = row.split("\t")
        if op == "0":
            bits, column, needs, selection = args.split(",")
            lines.append(f"\tif cp_session_launchable(now_bits: {bits}, column: {column}!=0)!={status}: return false")
            if status == "0":
                mounted[name] = ["false", "true"][int(result.split(",")[1])]
                lines.append(f"\tif cp_session_mount(selection: {selection}, needs: {needs}!=0)!={mounted[name]}: return false")
        elif op == "18":
            for i, word in enumerate(args.split(",")):
                lines.append(f"\tmsg[{i}]={word}")
            lines.append(f"\tif cp_session_bounds(mounted: {mounted[name]}, edit msg: msg.as_mut_slice())!={status}: return false")
            lines.append(f"\tif msg[0]!={result}: return false")
        else:
            continue
        count += 1
    return source + "\n" + "\n".join(lines) + "\n\treturn true\n", count
