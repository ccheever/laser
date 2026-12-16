"""Exercise the native sibling graph using the exact shared declarations."""
from assemble import here, scratch
import hashlib
import os
import re
import shutil


def check(run):
    d = scratch / "schema_test"
    d.mkdir(exist_ok=True)
    for p in (here / "oracle/imports").glob("*.lsrk"):
        shutil.copyfile(p, d / p.name)
    schema = here / "shared.lsrk"
    shutil.copyfile(schema, d / schema.name)
    rows = re.findall(r"^pub record (\w+):\n((?:\t.+\n)+)", schema.read_text(), re.M)
    assert len(rows) == schema.read_text().count("pub record ")
    names = ", ".join(name for name, _ in rows)
    lines = [f'from "shared.lsrk" import {names}', '@export_abi',
             'pub fn te_use_schema(seed: u32) -> u64:', '\tvar total: u64=0']
    count = 0
    for i, (name, fields) in enumerate(rows):
        args = []
        for field in fields.splitlines():
            key, ty = field.strip().split(": ")
            assert ty in ("u8", "u32", "u64", "i32", "i64")
            args.append(f"{key}: as_{ty}(seed&127)" if ty != "u32" else f"{key}: seed")
        lines.append(f'\tlet r{i}={name}({", ".join(args)})')
        for field in fields.splitlines():
            key, ty = field.strip().split(": ")
            lines.append(f"\ttotal=total+%as_u64(r{i}.{key})")
            count += 1
    (d / "consumer.lsrk").write_text("\n".join(lines)+"\n\treturn total\n")
    laser = os.environ["LASER"]
    run(laser, "build", "consumer.lsrk", "--release", "--lean", "--emit-abi", "api", cwd=d)
    (d / "probe.c").write_text(
        '#include "api/consumer.h"\nint main(void) { uint64_t value = 0;\n'
        f'return laser_te_use_schema(97, &value) || value != {97*count}; }}\n')
    run("clang", "-O3", "-std=c11", "-ffp-contract=off", "probe.c", "api/consumer.c",
        "api/shared.c", "-o", "probe", cwd=d)
    run("./probe", cwd=d)
    from test_report import checked
    checked(run, laser, "native.lsrk", cwd=d)
    from row_probe import exercise
    transfer = exercise(run, d, rows)
    cases = {name: ("check", name + ".lsrk") for name in
             ("argument", "change", "result", "layout", "metric", "boolean", "sum_use", "choice_producer", "choice_consumer", "payload_choice", "result_missing",
              "layout_missing", "flag_slice", "row_window")}
    cases["owned_result"] = ("build", "owned_result.lsrk", "--owner", "Example", "--lean", "--release", "--emit-abi", "bad")
    cases["owned"] = ("build", "owned.lsrk", "--owner", "Example", "--lean", "--release", "--emit-abi", "own")
    for target in ("native64", "wasm32"):
        cases[target] = ("build", "native.lsrk", "--lean", "--target=" + target,
                         *(("-o", "module.wasm") if target == "wasm32" else ("--emit-abi", "module")))
    # Record changes in compiler support without hard-wiring a permanent failure.
    results = {}
    for name, args in cases.items():
        p = run(laser, *args, cwd=d, probe=True)
        assert p.returncode >= 0
        diag = next((l for l in p.stdout.splitlines() if "[LSR0203]" in l),
                    next((l for l in p.stdout.splitlines() if "[LSR" in l),
                         p.stdout.splitlines()[0] if p.stdout else ""))
        results[name] = "supported" if not p.returncode else diag.replace(str(d)+"/", "")
    for name in ("argument","result","layout","change","metric","boolean","owned","native64","wasm32"):
        assert results[name]=="supported", results[name]
    return dict(transfer=transfer, records=len(rows), fields=count, sha256=hashlib.sha256(schema.read_bytes()).hexdigest(),
                probes=results)
