"""Controlled second leg of the dispatch pilot. Only transforms the generated fixture."""
from pathlib import Path
import json
import os
import re
import statistics
import tempfile
from dispatch import sources, COUNT, HERE, LASER, run

def lower(folder):
    sources(folder)
    run(*LASER, "build", "routes.lsr", "-o", "laser.c", cwd=folder)
    text = (folder / "laser.c").read_text()
    # @ref LLP 0068.036.006#revision-after-the-survey — isolate lowering cost, keeping the public adapter.
    wrapper = "static u32 f_route(u32 p_index, u32 p_x) {"
    prefix, after = text.split(wrapper)
    body, suffix = after.split("\n}\n")
    arms = re.findall(r"case \(\(u32\)(\d+)ull\):\s*\{\s*u32 (t\d+) = (item\d+)\(p_x\);\s*return \2;", body)
    assert [(int(k), f) for k, _, f in arms] == [(i, f"item{i}") for i in range(COUNT)]
    assert f"p_index >= ((u32){COUNT}ull)" in body
    names = ",".join(f for _, _, f in arms)
    new = (prefix + wrapper + body.split("switch (p_index)")[0] +
           "static u32 (*const items[])(u32) = {" + names + "};\n    return items[p_index](p_x);\n}\n" + suffix)
    (folder / "table_laser.c").write_text(new.replace("DOOR(route)", "DOOR(adapted)").replace('"route"', '"adapted"'))
    # Include C switch and Rust table controls. No independent bodies in any arm.
    c = (folder / "table.c").read_text().split("static unsigned")[0]
    c += "unsigned cases(unsigned i,unsigned x){switch(i){\n"
    c += "".join(f"case {k}: return {f}(x);\n" for k, _, f in arms) + "default:return 0;}}\n"
    (folder / "cases.c").write_text(c)
    rust = (folder / "routes.rs").read_text().split("#[no_mangle]")[0]
    rust += f'static TABLE: [unsafe extern "C" fn(u32)->u32; {COUNT}] = [{names}];\n'
    rust += '#[no_mangle] pub unsafe extern "C" fn by_pointer(i:u32,x:u32)->u32{\n'
    rust += 'match TABLE.get(i as usize){Some(f)=>f(x),None=>0}}\n'
    (folder / "ptr.rs").write_text(rust)
    run("rustc", "-O", "-C", "panic=abort", "--crate-type", "lib", "--emit", "obj", "ptr.rs", "-o", "ptr.o", cwd=folder)
    for name in ["laser", "table_laser", "cases", "table"]:
        run("clang", "-w", "-O3", "-DROUTE=table", "-c", name + ".c", "-o", name + ".o", cwd=folder)
    run("clang", "-O3", "-DN=" + str(COUNT), "-Droute=adapted", "-Dcopy=cases", "-Drust_route=by_pointer",
        HERE / "calls.c", "handlers.c", "table.o", "cases.o", "ptr.o", "table_laser.o", "-o", "bench", cwd=folder)
    rename = {"laser": "adapted", "c": "table", "c_copy": "c_switch", "rust": "rust_table"}
    result = {mode: [{rename[k]: v for k, v in row.items()} for row in rows]
              for mode, rows in json.loads(run("./bench", cwd=folder)).items()}
    ratios = {mode: {k: round(statistics.median(row[k]/row["table"] for row in rows), 4)
                      for k in rename.values()} for mode, rows in result.items()}
    heads = {}
    if os.uname().sysname == "Darwin":
        for name in ("laser", "table_laser", "table", "cases", "ptr"):
            asm = run("otool", "-tv", name + ".o", cwd=folder)
            heads[name] = [s[17:].strip() for s in asm.splitlines() if re.match(r"^[0-9a-f]{16}\s", s)][:12]
    return dict(ns_per_call=result, median_paired_ratio=ratios, first_instructions=heads)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as d:
        print(json.dumps(lower(Path(d)), indent=2))
