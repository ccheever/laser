"""Private boundaries exposed by mutation testing, including Wasm arena calls."""
import json
import check as q


def source():
    return "\n".join((q.access_source(), (q.oracle / "boundaries.lsrk").read_text(),
                      (q.oracle / "access_bounds.lsrk").read_text()))


def build():
    unit = source().replace("pub fn test_te_", "@export_abi\npub fn test_te_")
    count = q.test(unit, "guard_tests")
    q.run(q.laser, "build", "guard_tests.lsrk", "--target=wasm32", "--lean", "--release",
          "-o", "guard.wasm")
    js = (q.root / "oracle/wasm.mjs").read_text().replace("replay.wasm", "guard.wasm")
    (q.scratch / "guard.mjs").write_text(js)
    wasm = int(q.run("node", "guard.mjs"))
    assert wasm == count
    return dict(passed_per_arm=count, wasm=wasm, commands=q.commands)


if __name__ == "__main__":
    result = build()
    path = q.here / "guards.json"
    result.update(compiler_pin=q.compiler_pin(), ok=True)
    path.write_text(json.dumps(result, indent=2)+"\n")
    print(result)
