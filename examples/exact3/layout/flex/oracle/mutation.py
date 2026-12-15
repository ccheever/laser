"""Replay a kmutate copy on Wasm with isolated outputs. No Rust source is needed."""
import lzma
import os
from pathlib import Path
import sys
import tempfile

scratch = tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"])
os.environ["CARGO_TARGET_DIR"] = scratch.name
from workspace import HERE, OUT
from review import wasm, check_offers
import gate
import geo_gate


def replay(name):
    if name in ("alignment", "distribution"):
        code = gate.source()
        check_offers(code)
        if name == "alignment":
            code += Path("oracle/replay.lsrk").read_text()
            counts = dict(axes=8569)
        else:
            code += Path("oracle/rounds.lsrk").read_text()
            counts = dict(weights=70476, lines=2607)
    else:
        code = geo_gate.source()
        replay = Path("oracle/geo_replay.lsrk").read_text()
        if name == "style":
            from schema import projection_source
            code = projection_source()
            replay = replay.replace("if not fx_geo_guards():", "if not test_fx_projection() or not test_fx_slots() or not fx_geo_guards():")
        code += replay
        counts = dict(geometry=66330)
    for key in counts:
        (OUT / (key + ".bin")).write_bytes(lzma.decompress(Path("oracle", key + ".xz").read_bytes()))
    wasm(code, counts)


if __name__ == "__main__":
    replay(sys.argv[1])
