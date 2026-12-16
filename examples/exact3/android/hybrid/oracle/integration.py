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


def integration(root, work, flags, features, record, jvm=False):
    tree = work / "stock"
    package = tree / "android/hybrid"
    path = package / "src/fields.rs"
    original = path.read_text()
    assert original == (Path(os.environ["RUST_TREE"]) / "android/hybrid/src/fields.rs").read_text()
    source = (root / "lead/oracle/adapter/fields.rs").read_text()
    consts = re.findall(r"^const AH_(\w+): u32=(\d+)$",
                         (root / "lead/traits.lsrk").read_text(), re.M)
    assert len(consts)==original.count("pub const ")-original.count("pub const fn ")
    constants = "".join(f"pub const {key}: u32 = {val};\n" for key,val in consts)
    adapter = constants + source + declarations(original)
    for added in ("harvest.rs","compare.rs"):
        (package/"examples"/added).unlink(missing_ok=True)
    env = dict(os.environ, RUSTFLAGS=flags, AH_ADAPTER=str(work), AH_ABI=str(work / "abi"),
               AH_OVERFLOW_CHECKS="true", RUST_TEST_THREADS="2")
    cargo = ["cargo","test","--offline","--locked","-p","exact-android",*features,
             "--config","profile.test.package.exact-android.overflow-checks=true"]
    cmd = [*cargo,"--no-fail-fast"]
    if not jvm:
        original_visit = navigation.check_visits(
            root, tree, work, cargo, dict(os.environ, RUSTFLAGS=flags), record, suite, False)
    path.write_text(adapter)
    nav_path, nav_src = navigation.install(root, package)
    import bridge
    import combined
    bridge.install(root,package,combined.groups(),work)
    navigation.install_visits(root, package)
    if jvm:
        env["RUST_TEST_THREADS"]="1"
        cmd.extend(["--test","jvm_regressions","--test","native_views",
                    "--test","defect_pointer_occlusion","--test","predictive_back",
                    "--","--ignored","jvm","android_pointer_occlusion"])
        record.append(" ".join(cmd))
        print("+",record[-1],flush=True)
        result=suite(tree,cmd,env,work/"jvm.log")
        log = (work/"jvm.log").read_text()
        result["cases"] = re.findall(r"^test (\S+) \.\.\.",log,re.M)
        assert len(result["cases"])==result["passed"]
        for name in ("android_hybrid_kotlin_compiles_full_and_stub_and_passes_jvm_regressions",
                     "jvm_native_view_host_suite_runs","android_predictive_back_jvm_compile_and_regressions",
                     "android_pointer_occlusion_blocks_covered_targets_and_refuses_seeds"):
            assert any(case.endswith(name) for case in result["cases"]),name
        return result
    record.append(" ".join(cmd))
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
    refused = []
    fields = entries.copy()
    nav = navigation.bypasses()
    entries.update(nav)
    try:
        # Instrument the two adapters in one build. Select one early
        # return per test process and check the same case without it.
        for file,body,group in ((path,adapter,fields), (nav_path,nav_src,nav)):
            for name,(value,case) in group.items():
                pos = body.index("{",body.index("pub fn "+name+"("))+1
                guard = 'if std::env::var("AH_SKIP").as_deref()==Ok("'+name+'"){return '+value+';}'
                body = body[:pos]+guard+body[pos:]
            file.write_text(body)
        for name, (_,case) in entries.items():
            target = ["--lib"]
            if name=="encode_field_hints":
                target = ["--test","fields_1246"]
            if name=="mark_back_incoming":
                target = ["--test","predictive_back"]
            test = [*cargo,*target,case]
            record.append(" ".join(test)+" and AH_SKIP="+name)
            suite(tree,test,env,work / f"control_{name}.log")
            suite(tree,test,dict(env,AH_SKIP=name),work / f"bypass_{name}.log",True)
            refused.append(name)
            print("refused bypass",name,flush=True)
    finally:
        path.write_text(adapter)
        nav_path.write_text(nav_src)
    adapted_visit = navigation.check_visits(root, tree, work, cargo, env, record, suite, True)
    refused.extend(navigation.VISIT_CALLS)
    tabs = [*cargo, "--features", "back-to-first-tab", "--test", "predictive_back"]
    record.append(" ".join(tabs))
    tab_result = suite(tree,tabs,env,work/"back_to_first_tab.log")
    return dict(result, bypass_refused=refused, back_to_first_tab=tab_result,
                popped_visits=dict(reference=original_visit, adapter=adapted_visit))
