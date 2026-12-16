"""Pass each frozen row in both directions, then check an exclusive two-row loan."""
import json
import os
from assemble import here
from test_report import checked


def exercise(run, directory, records):
    imports = 'from "shared.lsrk" import ' + ", ".join(t for t, _ in records)
    declarations = [imports]
    tests = [imports]
    names = []
    fields = 0
    for i, (ty, body) in enumerate(records):
        update = f"te_update_{i}"
        loan = f"te_lend_{i}"
        names.extend((update, loan))
        keys = [line.strip().split(": ")[0] for line in body.splitlines()]
        fields += len(keys)
        new = ", ".join(f"{k}: {n+1}" for n, k in enumerate(keys))
        declarations += [
            f"pub fn {update}(edit current: {ty}, replacement: {ty}) -> {ty}:",
            "\tlet old=current",
            "\tcurrent=replacement",
            "\treturn old",
            f"pub fn {loan}(edit rows: Slice[{ty}], item: {ty}) -> bool:",
            "\tif rows.len!=2: return false",
            "\trows[1]=item",
            "\treturn true",
        ]
        tests += [
            "@export_abi",
            f"fn test_te_record_{i}() -> bool:",
            f"\tvar rows: FixedArray[{ty},2]=fixed_new()",
            "\tvar current=rows[0]",
            f"\tlet old={update}(edit current:, replacement: {ty}({new}))",
            f"\tif not {loan}(edit rows: rows.as_mut_slice(), item: current): return false",
        ]
        for n, k in enumerate(keys):
            tests.append(f"\tif old.{k}!=0 or rows[0].{k}!=0 or rows[1].{k}!={n+1}: return false")
        tests.append("\treturn true")
    tests.insert(1, 'from "record_ops.lsrk" import ' + ", ".join(names))
    (directory/"record_ops.lsrk").write_text("\n".join(declarations)+"\n")
    entry = "record_calls.lsrk"
    (directory/entry).write_text("\n".join(tests)+"\n")
    laser = os.environ["LASER"]
    result = checked(run, laser, entry, cwd=directory)
    assert result["passed"] == len(records)
    summary = dict(passed_per_arm=result["passed"], fields=fields)
    for target in ("native64", "wasm32"):
        v = json.loads(run(laser, "verify", entry, "--target="+target, "--lean", "--json", cwd=directory))
        assert v["ok"] and v["lean_certify_ok"] and v["counterexamples"] == 0
        approved = v["lean_approved_sites"]
        summary[target] = dict(approved=approved, residual=v["lean_total_sites"]-approved)
        output = ["--emit-abi","row_api"] if target == "native64" else ["-o","replay.wasm"]
        run(laser, "build", entry, "--release", "--lean", "--target="+target,*output,cwd=directory)
    summary["wasm"] = int(run("node", here/"oracle/wasm.mjs", cwd=directory))
    assert summary["wasm"] == result["passed"]
    return summary
