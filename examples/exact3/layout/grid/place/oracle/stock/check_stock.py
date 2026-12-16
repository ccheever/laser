"""Replay the solver's actual requests through the joined placement sources."""
from collections import Counter
import gzip
import hashlib
import json
from pathlib import Path
import sys

from fixtures import harvest_fixtures

sys.path.insert(0, "oracle")
import check as c
from growth import scaled_growth


def cases(rows):
    # The targeted edge suite fixes the explicit grid at two tracks.
    # Preserve the actual track count of each observation here.
    for i, row in enumerate(rows):
        if row.startswith("line "):
            names = "explicit first end a x b y mask l r definite start span".split()
            assert len(names) == len(row.split()) - 1
            args = ", ".join(f"{key}: {value}" for key, value in
                             zip(names, row.split()[1:]))
            yield f"pub fn test_gd_edges_{i}() -> bool:\n\treturn gd_line_test({args})\n"
        else:
            case, = c.replay([row])
            yield case.replace("_0()", f"_{i}()")


def replay(rows):
    edges = Path("oracle/edges.lsrk").read_text()
    edges = edges.replace("gd_line_test(first,", "gd_line_test(explicit, first,")
    edges = edges.replace("explicit: 2", "explicit:")
    # All traces share the same K functions. The two private allocation
    # checks belong to the targeted suite and run once in the Wasm join.
    phase = Path("oracle/phase_replay.lsrk").read_text().split("// Eight hash")[0]
    base = c.source() + c.native() + edges + Path("oracle/replay.lsrk").read_text()
    limits = scaled_growth() + Path("oracle/stock/limits.lsrk").read_text()
    private = limits.count("pub fn test_gd_")
    stock = limits + "\n".join(cases(rows))
    src = c.work / "stock.lsrk"
    src.write_text(base + phase + stock)
    result = json.loads(c.run(c.laser, "test", src, "--json"))
    # Version 2 includes the generated source path. Keep the report portable.
    for entry in result.get("entries", []):
        assert Path(entry["path"]) == src
        entry["path"] = "$WORK/" + src.name
    print(result, flush=True)
    assert result["ok"] and result["passed"] == len(rows) + private and not result["fuel_exhausted"]
    assert result["arms"] == ["native-o3", "native-asan-ubsan", "pilot"]

    # Use the same functions on Wasm, including occupancy and allocation
    # refusal. The targeted line cases have a fixed explicit grid width.
    targeted = Path("oracle/vectors.txt").read_text().splitlines()
    tests = "\n".join(c.replay(targeted)).replace("gd_line_test(", "gd_line_test(explicit: 2, ")
    tests = tests.replace("test_gd_", "test_gd_targeted_")
    suite = c.phase_helpers() + tests + stock
    count = suite.count("pub fn test_gd_")
    assert count == len(targeted) + len(rows) + private + 2
    src.write_text(base + suite.replace("pub fn test_gd_", "pub fn gd_check_"))
    wasm = c.work / "stock.wasm"
    c.run(c.laser, "build", src, "--target=wasm32", "--lean", "--release", "-o", wasm)
    passed = int(c.run("node", "oracle/stock/wasm.js", wasm, count))
    assert passed == count
    return dict(stock=result, wasm=passed)


def audit_controls(boundary):
    # Exercise the reviewer's changes against the *same* private cases
    # and Rust answers as the full replay. Report their domains separately.
    limits = Path("oracle/stock/limits.lsrk").read_text()
    axis = limits[limits.index("pub fn test_gd_repeat_axis_boundary"):]
    axis = axis[:axis.index("\n// Exercise growth")]
    wide = limits[limits.index("pub fn test_gd_repeat_host_limits"):]
    source = c.source()
    tests = (Path("oracle/edges.lsrk").read_text() + Path("oracle/replay.lsrk").read_text()
             + axis + "\n" + wide + "\n".join(c.replay(boundary)))
    path = c.work / "audit.lsrk"

    def check(code, reject=False):
        path.write_text(code + tests)
        return json.loads(c.run(c.laser, "test", path, "--json", reject=reject))

    base = check(source)
    assert base["ok"] and base["passed"] == tests.count("pub fn test_gd_")
    results = {}
    for name, old, new, domain in [
        ("A7", "axis<2 and present", "axis<=2 and present", "K presence flag only"),
        ("A9", "axis.minimum!=0", "axis.minimum>0", "private Rust geometry"),
        ("A10", "if at>fixed or tracks==0", "if at>=fixed or tracks==0", "K host lengths"),
        # A12 itself was dead. Reject the adjacent *reachable* equality.
        ("A12-edge", "if high-low>as_i64(maximum)",
         "if high-low==GD_COORD_MIN or high-low>as_i64(maximum)", "Rust extent_after"),
    ]:
        assert source.count(old) == 1, old
        bad = check(source.replace(old, new), reject=True)
        assert bad["failed"] > 0 and not bad["fuel_exhausted"], bad
        results[name] = dict(domain=domain, failed=bad["failed"])
    return results


def main():
    here = Path("oracle/stock")
    data = c.evidence
    data.pop("rung3")
    data["rustc"] = c.run("rustc", "--version", cwd=c.rust).strip()
    data["compiler"] = c.run("printenv", "K_PIN").strip()
    data["rust"] = c.run("printenv", "EXACT3_PIN").strip()
    rows, data["harvest"] = harvest_fixtures(c.run, c.rust, c.work)
    data["kinds"] = Counter(row.split(" ", 1)[0] for row in rows)
    data["steps"] = sum(int(r.split(" ", 9)[8]) for r in rows if r.startswith("phase "))
    raw = ("\n".join(rows) + "\n").encode()
    assert gzip.decompress((here / "vectors.txt.gz").read_bytes()) == raw
    data["sha256"] = hashlib.sha256(raw).hexdigest()
    binary = c.work / "boundaries"
    c.run("rustc", c.root / here / "boundaries.rs", *c.harness(), "-o", binary, cwd=c.rust)
    fresh = c.run(binary)
    assert fresh == (here / "boundaries.txt").read_text() + (here / "extent_boundaries.txt").read_text()
    boundary_kinds = Counter(row.split()[0] for row in fresh.splitlines())
    data["repeat_boundaries"] = boundary_kinds["repeat"]
    data["extent_boundaries"] = boundary_kinds["extent"]
    data.update(replay(rows + fresh.splitlines()))
    data["audit_controls"] = audit_controls(fresh.splitlines())
    (here / "evidence.json").write_text(json.dumps(data, indent=2) + "\n")


if __name__ == "__main__":
    main()
