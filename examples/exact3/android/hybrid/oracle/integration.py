"""Install only in the copied package and run the original suites."""
from pathlib import Path
import os
import re
import subprocess
import navigation


def declarations(original):
    # Keep both Rust record layouts and the exact inline test module.
    hints = original[original.index("#[derive(Clone, Copy"):original.index("/// Pack editor")]
    state = original[original.index("#[derive(Clone, Debug"):original.index("impl FieldReconcileState")]
    tests = original[original.index("#[cfg(test)]"):]
    return hints + state + tests


def suite(tree, cmd, env, log, expect_failure=False):
    with log.open("w") as f:
        p = subprocess.run(cmd, cwd=tree, env=env, stdout=f, stderr=subprocess.STDOUT, text=True)
    s = log.read_text()
    totals = re.findall(r"test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;", s)
    counts = dict(zip(("passed", "failed", "ignored"), map(sum,zip(*map(lambda v: map(int,v),totals)))))
    if expect_failure:
        if p.returncode and counts.get("failed",0)>0:
            return counts
    else:
        if not p.returncode and counts.get("passed",0):
            print(counts,flush=True)
            return counts
    print(s[-3500:])
    raise RuntimeError(f"unexpected test outcome in {log.name}")


def integration(root, work, flags, features, record):
    tree = work / "stock"
    package = tree / "android/hybrid"
    path = package / "src/fields.rs"
    original = path.read_text()
    assert original == (Path(os.environ["RUST_TREE"]) / "android/hybrid/src/fields.rs").read_text()
    source = (root / "oracle/adapter/fields.rs").read_text()
    consts = re.findall(r"^const AH_(\w+): u32=(\d+)$",
                         (root / "lead/traits.lsrk").read_text(), re.M)
    assert len(consts)==original.count("pub const ")-original.count("pub const fn ")
    constants = "".join(f"pub const {key}: u32 = {val};\n" for key,val in consts)
    adapter = constants + source + declarations(original)
    for added in ("harvest.rs","compare.rs"):
        (package/"examples"/added).unlink(missing_ok=True)
    env = dict(os.environ, RUSTFLAGS=flags, AH_ADAPTER=str(work), AH_ABI=str(work / "abi"), RUST_TEST_THREADS="2")
    cargo = ["cargo","test","--offline","--locked","-p","exact-android",*features]
    cmd = [*cargo,"--no-fail-fast"]
    record.append(" ".join(cmd))
    path.write_text(adapter)
    nav_path, nav_src = navigation.install(root, package)
    print("+ full adapter suite",flush=True)
    result = suite(tree,cmd,env,work / "integrated.log")
    # Refuse a missing K call at each public forwarding entry. Require a
    # failed Rust assertion in a test, never a build or linker failure.
    entries = {
        "pack_traits": ("0","packed_traits_round_trip"),
        "unpack_traits": ("DecodedFieldHints::default()","packed_traits_round_trip"),
        "encode_field_hints": ("()","field_hints_wire_projects"),
        "decode_utf16_strict": ("None","utf16_decoder_preserves"),
        **{n: ("false","e9_reconcile") for n in
           ("on_user_type","on_engine_text","on_post_complete","on_composition_ended")}
    }
    refused=[]
    try:
        for name, (value,case) in entries.items():
            pos = adapter.index("{",adapter.index("pub fn "+name+"("))+1
            path.write_text(adapter[:pos]+f"\nreturn {value};\n"+adapter[pos:])
            target = ["--test","fields_1246"] if name=="encode_field_hints" else ["--lib"]
            test = [*cargo,*target,case]
            record.append(" ".join(test)+" (bypass "+name+")")
            suite(tree,test,env,work / f"bypass_{name}.log",True)
            refused.append(name)
            print("refused bypass",name,flush=True)
    finally:
        path.write_text(adapter)
    refused += navigation.bypasses(nav_path, nav_src, tree, cargo, env, work, record, suite)
    tabs = [*cargo, "--features", "back-to-first-tab", "--test", "predictive_back"]
    record.append(" ".join(tabs))
    tab_result = suite(tree,tabs,env,work/"back_to_first_tab.log")
    return dict(result, bypass_refused=refused, back_to_first_tab=tab_result)
