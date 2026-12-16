"""Build the cumulative client program that game/core can vendor in one module graph."""
import hashlib
import json
from test_report import test_arguments, complete
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
from dependencies import VENDOR
from records import joined_fragment


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def execute(*args):
    args = test_arguments(args)
    result = subprocess.run(args, check=True, stdout=subprocess.PIPE, text=True)
    complete(args, result.stdout, result.returncode)
    return result.stdout


def providers():
    source = Path("shared/core")
    laser = os.environ["LASER"]
    pin = os.environ.get("K_PIN") or os.environ["LASER_PIN"]
    modules = sorted(p for p in source.glob("*.lsrk") if not p.name.endswith("_test.lsrk"))
    assert modules
    clients = [p.with_name(p.stem + "_test.lsrk") for p in modules]
    assert sorted(source.glob("*_test.lsrk")) == clients
    imports = set()
    bodies = []
    exports = []
    for unit, client in zip(modules, clients):
        lines = client.read_text().splitlines()
        names = [line for line in lines if line.startswith("from ")]
        assert any(line.startswith('from "' + unit.name + '" import ') for line in names)
        imports.update(names)
        bodies.append("\n".join(line for line in lines if not line.startswith("from ")))
        exports.extend(re.findall(r"^pub fn (test_gs_\w+)\(", bodies[-1], re.M))
    assert exports and len(set(exports)) == len(exports)
    # Import the public form of the frozen snapshot once, and use it
    # directly with the original private store operations.
    frozen = Path("types.lsrk")
    record = re.search(r"^record GsPresentWork:\n(?:\t.*\n)+", frozen.read_text(), re.M)
    assert "pub " + record[0] in (source/"meter.lsrk").read_text()
    modules.append(Path("shared/kind.lsrk"))
    bindings = [*VENDOR, frozen, *(Path(p) for p in (
        "base/present_work.lsrk", "base/work.lsrk", "index/prepared.lsrk",
        "save/capture.lsrk", "save/staged.lsrk", "save/column_codec.lsrk",
        "query/dense.lsrk", "marks/words.lsrk"))]
    sources = [joined_fragment(p).replace(record[0], "") for p in bindings]
    # The two fingerprints include every output in order. Get fresh
    # answers from the pinned libraries, never from a checked-in K result.
    stock = execute("cargo", "run", "--offline", "--locked", "--quiet",
                    "--manifest-path", "oracle/Cargo.toml", "--bin", "store-clients")
    banks, decode = map(int, stock.split())
    replay = Path("oracle/clients.lsrk").read_text()
    bodies.append(replay.replace("EXPECTED_BANKS", str(banks)).replace("EXPECTED_DECODE", str(decode)))
    imports.add('from "kind.lsrk" import gs_kind_install')
    exports.extend(re.findall(r"^pub fn (test_gs_\w+)\(", replay, re.M))
    assert len(exports) == len(set(exports))
    graph = "\n".join([*sorted(imports), "", *sources, *bodies]) + "\n"
    result = dict(compiler_pin=pin, rust_pin=os.environ.get("EXACT3_PIN"), command="./check.sh providers",
                  sources={str(p): digest(p) for p in modules + clients + bindings},
                  client_sha256=hashlib.sha256(graph.encode()).hexdigest(), exports=exports)
    result["stock"] = dict(oracle_sha256=digest(Path("oracle/clients.rs")),
                           replay_sha256=digest(Path("oracle/clients.lsrk")), map_edits=204, map_reads=1128, decode_cases=3840,
                           banks=banks, decode=decode)
    with tempfile.TemporaryDirectory(dir=os.environ["TMPDIR"]) as tmp:
        entry = Path(tmp)/"client.lsrk"
        wasm = Path(tmp)/"client.wasm"
        for path in modules:
            shutil.copyfile(path, entry.parent/path.name)
        entry.write_text(graph)
        verdict = json.loads(execute(laser, "test", entry, "--json"))
        assert verdict["ok"] and verdict["passed"] == len(exports) and not verdict["failed"], verdict
        assert set(verdict["arms"]) == {"native-o3", "native-asan-ubsan", "pilot"}
        result.update(arms=verdict["arms"], passed=verdict["passed"])
        execute(laser, "build", entry, "--target=wasm32", "--release", "--lean", "-o", wasm)
        result["wasm_tests"] = int(execute("node", "oracle/wasm.js", wasm))
        assert result["wasm_tests"] == len(exports)
    (source/"evidence.json").write_text(json.dumps(result, indent=2)+"\n")
    print(f"Core clients: {len(exports)} passed on each of native, ASan/UBSan, Pilot and Wasm")


if __name__ == "__main__":
    providers()
