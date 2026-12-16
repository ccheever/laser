"""Run unmodified provider tests against the joined archive in a disposable overlay."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import re
import subprocess
import sys

root = Path.cwd()
sys.path.insert(0, str(root / "oracle"))
from adapter import overlay
import compiler_guard
import tier_overlay
import compile_overlay
import wrapper_overlay
import resident_overlay
import handover_overlay
import cargo_rows_overlay
import runtime_overlay
import metadata_overlay
import host_build_overlay
import publisher_overlay
import destinations_overlay
import select_overlay
import watch_overlay
import home_overlay
import chain_overlay
import read_overlay

entries = {
    **tier_overlay.entries,
    **compile_overlay.entries,
    **wrapper_overlay.entries,
    **resident_overlay.entries,
    **handover_overlay.entries,
    **cargo_rows_overlay.entries,
    **runtime_overlay.entries,
    **metadata_overlay.entries,
    **host_build_overlay.entries,
    **publisher_overlay.entries,
    **destinations_overlay.entries,
    **select_overlay.entries,
    **watch_overlay.entries,
    **home_overlay.entries,
    **chain_overlay.entries,
    **read_overlay.entries,
    "configuration": ("cargo_configuration", "device_inputs_tests.rs", "cargo_configuration_records_name_discovered_files"),
    **{k: (fn, "catalogue_tests.rs",
           "catalogue_miss_refuses_an_unkeyed_include_and_build_script_file")
       for k, fn in [("fresh", "archive_fresh"), ("plan", "check_compiler_inputs"), ("visit", "check_path"), ("read", "read_record"), ("rule", "dependencies"), ("record", "dependency_record"), ("normalize", "normalize")]},
    "audit": ("check_build_environment", "catalogue_tests.rs",
              "catalogue_cargo_records_reject_an_undeclared_environment_input"),
    "manifest": ("root_manifest_input", "catalogue_metadata_tests.rs",
                 "root_manifest_input_excludes_only_workspace_member_lists"),
    "host": ("host_artifacts", "device_inputs_tests.rs", "host_inputs_are_read_from_cargo_records"),
}


def install(tool, kinds, adapters, probes=False):
    build = tool / "src/build"
    original = Path(os.environ["RUST_TREE"]) / "apple/tool/src/build"
    changed = {}
    if set(kinds).intersection(tier_overlay.entries):
        target=build/"catalogue.rs"
        assert target.read_bytes()==(original/target.name).read_bytes()
        changed[target]=tier_overlay.install(target.read_text(),adapters,probes)
    if set(kinds).intersection(read_overlay.entries):
        assert set(read_overlay.entries) <= set(kinds)
        target=build/"catalogue.rs"
        assert target.read_bytes()==(original/target.name).read_bytes()
        changed[target]=read_overlay.install(changed.get(target,target.read_text()),adapters,probes)
    if set(kinds).intersection(chain_overlay.entries):
        assert set(chain_overlay.entries) <= set(kinds)
        target=build/"catalogue.rs"
        assert target.read_bytes()==(original/target.name).read_bytes()
        changed[target]=chain_overlay.install(changed.get(target,target.read_text()),adapters,probes)
    if set(kinds).intersection(home_overlay.entries):
        assert set(home_overlay.entries) <= set(kinds)
        target=build/"catalogue.rs"
        assert target.read_bytes()==(original/target.name).read_bytes()
        changed[target]=home_overlay.install(changed.get(target,target.read_text()),adapters,probes)
    if set(kinds).intersection(watch_overlay.entries):
        assert set(watch_overlay.entries) <= set(kinds)
        target=build/"catalogue.rs"
        assert target.read_bytes()==(original/target.name).read_bytes()
        changed[target]=watch_overlay.install(changed.get(target,target.read_text()),adapters,probes)
    if set(kinds).intersection(select_overlay.entries):
        assert set(select_overlay.entries) <= set(kinds)
        target=build/"catalogue.rs"
        assert target.read_bytes()==(original/target.name).read_bytes()
        changed[target]=select_overlay.install(changed.get(target,target.read_text()),adapters,probes)
        target=build/"catalogue_inputs.rs"
        assert target.read_bytes()==(original/target.name).read_bytes()
        changed[target]=select_overlay.keys(target.read_text(),probes)
    if set(kinds).intersection(destinations_overlay.entries):
        assert set(destinations_overlay.entries) <= set(kinds)
        target=build/"catalogue.rs"
        assert target.read_bytes()==(original/target.name).read_bytes()
        changed[target]=destinations_overlay.install(changed.get(target,target.read_text()),adapters,probes)
    if set(kinds).intersection(publisher_overlay.entries):
        assert set(publisher_overlay.entries) <= set(kinds)
        target=build/"catalogue.rs"
        assert target.read_bytes()==(original/target.name).read_bytes()
        changed[target]=publisher_overlay.install(changed.get(target,target.read_text()),adapters,probes)
        publisher_overlay.providers(changed,build,original,adapters)
    if set(kinds).intersection(host_build_overlay.entries):
        assert set(host_build_overlay.entries) <= set(kinds)
        target=build/"catalogue.rs"
        assert target.read_bytes()==(original/target.name).read_bytes()
        changed[target]=host_build_overlay.install(changed.get(target,target.read_text()),adapters,probes)
    if set(kinds).intersection(metadata_overlay.entries):
        assert set(metadata_overlay.entries) <= set(kinds)
        target=build/"catalogue.rs"
        assert target.read_bytes()==(original/target.name).read_bytes()
        changed[target]=metadata_overlay.install(changed.get(target,target.read_text()),adapters,probes)
    if set(kinds).intersection(runtime_overlay.entries):
        assert set(runtime_overlay.entries) <= set(kinds)
        target=build/"catalogue.rs"
        assert target.read_bytes()==(original/target.name).read_bytes()
        changed[target]=runtime_overlay.install(changed.get(target,target.read_text()),adapters,probes)
    if set(kinds).intersection(cargo_rows_overlay.entries):
        assert set(cargo_rows_overlay.entries) <= set(kinds)
        target=build/"catalogue.rs"
        assert target.read_bytes()==(original/target.name).read_bytes()
        changed[target]=cargo_rows_overlay.install(changed.get(target,target.read_text()),adapters,probes)
    if set(kinds).intersection(handover_overlay.entries):
        assert set(handover_overlay.entries) <= set(kinds)
        target=build/"catalogue.rs"
        assert target.read_bytes()==(original/target.name).read_bytes()
        changed[target]=handover_overlay.install(changed.get(target,target.read_text()),adapters,probes)
    if "resident" in kinds:
        assert {"wrapper","configuration","fresh"} <= set(kinds)
        target=build/"catalogue.rs"
        assert target.read_bytes()==(original/target.name).read_bytes()
        changed[target]=resident_overlay.install(changed.get(target,target.read_text()),adapters,probes)
    if set(kinds).intersection(wrapper_overlay.entries):
        target=build/"catalogue.rs"
        assert target.read_bytes()==(original/target.name).read_bytes()
        changed[target]=wrapper_overlay.install(changed.get(target,target.read_text()),adapters,probes)
    if "host_build" in kinds or "publisher" in kinds or "select" in kinds or set(kinds).intersection(compile_overlay.entries) or set(kinds).intersection(wrapper_overlay.entries):
        target=build/"catalogue.rs"
        assert target.read_bytes()==(original/target.name).read_bytes()
        changed[target]=compile_overlay.install(changed.get(target,target.read_text()),adapters,probes)
    for kind in kinds:
        if kind in tier_overlay.entries or kind in compile_overlay.entries or kind in wrapper_overlay.entries or kind in chain_overlay.entries or kind in home_overlay.entries or kind in watch_overlay.entries or kind in select_overlay.entries or kind in destinations_overlay.entries or kind in publisher_overlay.entries or kind in host_build_overlay.entries or kind in metadata_overlay.entries or kind in runtime_overlay.entries or kind in cargo_rows_overlay.entries or kind in handover_overlay.entries or kind in resident_overlay.entries or kind in read_overlay.entries:
            continue
        target = build / ("catalogue_audit.rs" if kind in ("plan", "audit", "rule", "record", "normalize", "visit", "read") else "catalogue.rs")
        assert target.read_bytes() == (original / target.name).read_bytes()
        source = changed.get(target, target.read_text())
        name, test, _ = entries[kind]
        assert (build / test).read_bytes() == (original / test).read_bytes()
        visibility = "" if kind in ("rule", "record", "visit", "read", "fresh") else "pub(super) "
        start = source.index(visibility + "fn " + name + "(")
        end = source.index("\n}", start) + 2
        body = (adapters / (kind + ".rs")).read_text().rstrip()
        if probes:
            # A second version calls the same adapter but substitutes the
            # original Rust result, so ordinary differential checks pass.
            # The per-call probes must detect that lost dependency.
            stock = source[start:end].replace("fn " + name + "(", "fn at_stock_" + name + "(", 1)
            linked = instrument(body, kind).replace("fn " + name + "(", "fn at_linked_" + name + "(", 1)
            arg = "output, workspace, build, &covers" if kind == "plan" else re.search(r"fn \w+\((\w+):", body)[1]
            if kind == "fresh":
                arg = "archive, output"
            if kind == "visit":
                arg = "path, build, covers"
            if kind == "read":
                arg = "record, build"
            signature = body[:body.index("{")]
            body = stock + "\n" + linked + "\n" + signature + """{
    let result = at_linked_NAME(ARG);
    if std::env::var_os("AT_RETURN_RUST_NAME").is_some() {
        return at_stock_NAME(ARG);
    }
    result
}""".replace("NAME", name).replace("ARG", arg)
            if kind == "rule":
                # The two opaque iterators have different concrete types.
                # Materialize them only in the substitution test build.
                for call in ["at_linked_", "at_stock_"]:
                    term = call + name + "(" + arg + ")"
                    assert body.count(term) == 1
                    body = body.replace(term, term + ".map(|it| it.collect::<Vec<_>>().into_iter())")
        source = source[:start] + body + source[end:]
        changed[target] = source
    if "read" in kinds or "visit" in kinds:
        target = build / "catalogue_audit.rs"
        helper = (adapters / "issue.rs").read_text()
        changed[target] += "\n" + (instrument(helper, "issue") if probes else helper)
    if "plan" in kinds and not probes:
        # Replace the entire file so no Rust planner or helper can run.
        parts = ("plan", "read", "audit", "normalize", "visit", "issue")
        assert set(parts[:-1]) <= set(kinds)
        changed[build / "catalogue_audit.rs"] = "use super::*;\n" + "\n".join(
            (adapters / (name + ".rs")).read_text() for name in parts)
    for target, source in changed.items():
        target.write_text(source)


def instrument(body, kind):
    # Negative controls exist only in the temporary test build.
    if kind == "fresh":
        before = "let code = crate::at_bridge::at_catalogue_fresh"
        after = '.expect("K archive freshness");'
        name, result, bad = kind, "code", "0u32"
    elif kind == "configuration":
        before = "let size = crate::at_bridge::at_catalogue_configuration"
        after = '.expect("K Cargo configuration");'
        name, result, bad = kind, "size", "0i64"
    elif kind == "plan":
        before = "let code = crate::at_bridge::at_audit_plan"
        after = '.expect("K compiler inputs");'
        name, result, bad = kind, "code", "5u32"
    elif kind == "visit":
        before = "let code = crate::at_bridge::at_audit_walk"
        after = '.expect("K audit request");'
        name, result, bad = kind, "code", "10u32"
    elif kind == "read":
        before = "let code = crate::at_bridge::at_audit_visit"
        after = '.expect("K record request");'
        name, result, bad = kind, "code", "12u32"
    elif kind == "issue":
        before = "let n = crate::at_bridge::at_audit_issue"
        after = '.expect("K audit diagnostic");'
        name, result, bad = kind, "n", "1i64"
    elif kind == "rule":
        before = "let count = k::at_audit_rule"
        after = '.expect("K dependency paths");'
        name, result, bad = kind, "count", "0i64"
    elif kind == "record":
        before = "let size = crate::at_bridge::at_audit_record"
        after = '.expect("K record path");'
        name, result, bad = kind, "size", "-1i64"
    elif kind == "normalize":
        before = "let n = crate::at_bridge::at_audit_normalize"
        after = '.expect("K normalized path");'
        name, result, bad = kind, "n", "0i64"
    elif kind == "audit":
        before = "let n = crate::at_bridge::at_audit_environment"
        after = '.expect("K build environment");'
        name, result, bad = "audit", "n", "0i64"
    elif kind == "manifest":
        before = "let n = crate::at_bridge::at_catalogue_manifest"
        after = '.expect("K manifest projection");'
        name, result, bad = "manifest", "n", "0i64"
    else:
        before = "let code = k::at_catalogue_host_artifacts"
        after = '.expect("K host selection");'
        name, result, bad = "host", "code", "2u32"
    assert body.count(before) == body.count(after) == 1
    body = body.replace(before, f'let {result} = if std::env::var_os("AT_SKIP_{name}").is_some() '
                        + '{ ' + bad + ' } else { ' + before.split(" = ")[1])
    body = body.replace(after, after[:-1] + ' };\n'
                        + f'        let {result} = if std::env::var_os("AT_REPLACE_{name}").is_some() '
                        + '{ ' + bad + ' } else { ' + result + ' };')
    if kind == "host":
        call = 'k::at_host_error(code, &mut dst).expect("K host diagnostic")'
        assert body.count(call) == 1
        body = body.replace(call, 'if std::env::var_os("AT_SKIP_error").is_some() { 1 } else { '
                            + call + ' };\n            let n = if std::env::var_os("AT_REPLACE_error").is_some() '
                            + '{ 1 } else { n }')
    return body


def check(folder, kinds, adapters, info=None, *, probes=True):
    pin = compiler_guard.identity()
    if info is None:
        info = json.loads((folder.parent / "joined-targets.json").read_text())
    assert not info["failures"] and all(info[k] == v for k, v in pin.items())
    assert info["exact3_pin"] == os.environ["EXACT3_PIN"]
    assert info["joined"]["sha256"] == hashlib.sha256((folder / "apple_join.lsrk").read_bytes()).hexdigest()
    subprocess.run([sys.executable, "-B", "oracle/workspace.py"], check=True)
    assert (overlay.work / ".controls-workspace").is_file()
    shutil.copyfile(folder / "abi/apple_join.rs", folder / "abi/apple_tool.rs")
    os.environ["AT_WORK"] = str(folder)
    overlay.install(folder)
    install(overlay.tool, kinds, adapters, probes=probes)
    command = ["cargo", "test", "--jobs", "1", "--offline", "--locked", "-p", "exact-apple-tool",
               "--lib", "--no-run", "--message-format=json-render-diagnostics"]
    env = overlay.isolated()
    with (folder / "provider-build.log").open("w") as log:
        output = subprocess.run(command, cwd=overlay.tree, env=env, stdout=subprocess.PIPE,
                                stderr=log, check=True, text=True)
    records = [json.loads(line) for line in output.stdout.splitlines()]
    binary, = [r["executable"] for r in records if r.get("executable") and r["profile"]["test"]]
    results = {}
    device = {}
    if "select" in kinds:
        # The linked test binary stays on the workspace compiler. The
        # test asks rustc to locate device libraries at run time.
        device["binary_compiler"]=subprocess.check_output(["rustc","--version"],cwd=overlay.tool,env=env,text=True).strip()
        toolchain=env.get("AT_CATALOGUE_DEVICE_TOOLCHAIN")
        runtime={**env,"RUSTUP_TOOLCHAIN":toolchain} if toolchain else env
        device["runtime_compiler"]=subprocess.check_output(["rustc","--version"],cwd=overlay.tool,env=runtime,text=True).strip()
        if toolchain and probes:
            for suffix, switches in [("k",{}),("stock",{"AT_RETURN_RUST_load_recipes":"1"})]:
                child=subprocess.run([binary,"--test-threads=1","--ignored",select_overlay.case],cwd=overlay.tool,
                                     env={**env,**switches},stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
                (folder/("device-pin-"+suffix+".log")).write_text(child.stdout)
                device[suffix+"_exit"]=child.returncode
                if child.returncode:
                    assert child.returncode==101 and "read Rust libraries for aarch64-apple-ios" in child.stdout and "No such file or directory" in child.stdout, child.stdout[-1400:]
                    device[suffix+"_error"]=next(x for x in child.stdout.splitlines() if "read Rust libraries for" in x)
            assert device["k_exit"]==device["stock_exit"]

    for kind in kinds:
        name, test, case = entries[kind]
        original = Path(os.environ["RUST_TREE"]) / "apple/tool/src/build" / test
        assert original.read_bytes() == (overlay.tool / "src/build" / test).read_bytes()
        def run(label, faults, *, fallback=False):
            switches = dict(faults)
            if fallback:
                switches["AT_RETURN_RUST_" + name] = "1"
            if kind=="select" and toolchain:
                switches["RUSTUP_TOOLCHAIN"]=toolchain
            opts = ["--ignored"] if kind=="select" else []
            proc = subprocess.run([binary, "--test-threads=1", *opts, case], cwd=overlay.tool, env={**env, **switches},
                                  stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
            (folder / (label + ".log")).write_text(proc.stdout)
            if not faults or fallback:
                assert proc.returncode == 0 and "1 passed; 0 failed" in proc.stdout, proc.stdout[-1200:]
            else:
                assert proc.returncode == 101 and "0 passed; 1 failed" in proc.stdout, proc.stdout[-1200:]
            assert case in proc.stdout
            return proc.returncode
        controls = ["AT_" + op + "_" + key for key in ([kind, "error"] if kind == "host" else [kind, "issue"] if kind == "visit" else [kind])
                    for op in ("SKIP", "REPLACE")]
        baseline = run(kind, {})
        if not probes:
            result_key = "ReadFiles::read" if kind=="cfg_read" and "routing" in kinds else name
            assert result_key not in results, (kind,result_key)
            results[result_key] = dict(test=test,case=case,sha256=hashlib.sha256(original.read_bytes()).hexdigest(),exit=baseline)
            continue
        refused = {c: run(c, {c: "1"}) for c in controls}
        stock = run(kind + "-rust", {}, fallback=True)
        substitutions = {c: run(c + "-rust", {c: "1"}, fallback=True) for c in controls}
        assert stock == baseline and all(substitutions[c] != refused[c] for c in controls)
        results[name] = dict(test=test, case=case, sha256=hashlib.sha256(original.read_bytes()).hexdigest(),
                             exit=baseline, controls=refused, calls_then_returns_rust=substitutions)
    if not probes and "resident" in kinds:
        for case in resident_overlay.more:
            proc = subprocess.run([binary, "--test-threads=1", case], cwd=overlay.tool, env=env,
                                  stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
            (folder / (case+".log")).write_text(proc.stdout)
            assert proc.returncode == 0 and "1 passed; 0 failed" in proc.stdout and case in proc.stdout, proc.stdout[-1200:]
            results[case] = dict(test="device_inputs_tests.rs",case=case,exit=proc.returncode,
                                 sha256=results["compile_resident_with"]["sha256"])
    if not probes and "compile" in kinds:
        case = "catalogue_miss_rebuilds_a_changed_source_with_an_old_timestamp"
        proc = subprocess.run([binary, "--test-threads=1", "--ignored", case], cwd=overlay.tool, env=env,
                              stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        (folder / "stale-mtime.log").write_text(proc.stdout)
        assert proc.returncode == 0 and "1 passed; 0 failed" in proc.stdout and case in proc.stdout, proc.stdout[-1200:]
        results["stale_mtime"] = dict(test="catalogue_tests.rs",case=case,exit=proc.returncode,
                                      sha256=results["compile_archive"]["sha256"])
    compiler_guard.verify(pin)
    stats = dict(**pin, graph=info["joined"]["sha256"], results=results)
    if device: stats["device_runtime"]=device
    if not probes:
        source = (overlay.tool / "src/build/catalogue_audit.rs").read_bytes()
        assert b"at_stock_" not in source and b"at_audit_plan(" in source
        stats["audit_adapter_sha256"] = hashlib.sha256(source).hexdigest()
        if "handover" in kinds:
            import catalogue_bodies
            stats["catalogue_bodies"] = catalogue_bodies.verify(
                (Path(os.environ["RUST_TREE"])/"apple/tool/src/build/catalogue.rs").read_text(),
                (overlay.tool/"src/build/catalogue.rs").read_text())
    (folder / "provider-check.json").write_text(json.dumps(stats, indent=2) + "\n")
    print(results, flush=True)


if __name__ == "__main__":
    if len(sys.argv) < 3 or not set(sys.argv[2:]) <= set(entries):
        raise SystemExit("usage: input_overlay.py JOINED_DIR [manifest host audit rule normalize record read visit plan]")
    check(Path(sys.argv[1]).resolve(), sys.argv[2:], Path(__file__).resolve().parent / "adapter")
