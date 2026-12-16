"""Rebuild immutable Rust answers, then run K, mutation and overlay checks."""
from pathlib import Path
import writers, bypass, runpy, test_report
from layouts import consumers
from focus import focus
from schema import provider as schema_provider, prepare_generator, generator_vectors
from groups import prepare, declared, publish_joined
from integrate import benchmark, overlay, suites
import csv, hashlib, json, os, platform, re, shlex, shutil, subprocess, sys

rust = Path(os.environ["RUST_TREE"]) if "RUST_TREE" in os.environ else None
target = Path(os.environ["CARGO_TARGET_DIR"])
work = target / "ks-build"
laser = shutil.which(os.environ["LASER"])
assert laser, "LASER must be an executable"
abi = work / "abi"
base_text = "vendor/base/snapshot/007/text"
oracle = Path("oracle")
arms = ["native-o3", "native-asan-ubsan", "pilot"]
report = dict(rust_pin=os.environ.get("EXACT3_PIN"),
              host=platform.platform(), setup={}, rung1={}, rung2={}, rung3={},
              wasm32={}, crate_rung3=False, failures=[])
bench = sys.argv[1:]==["bench"]
standalone = sys.argv[1:]==["build"]
assert bench or standalone or not sys.argv[1:]
stage = report["setup"]
scope=os.environ.get("KS_GROUP")


def run(*args, env=None, rejected=False):
    cmd = shlex.join(list(map(str, args)))
    if env:
        cmd = " ".join(k+"="+shlex.quote(v) for k,v in env.items())+" "+cmd
    stage.setdefault("commands", []).append(cmd.replace(str(target), "$CARGO_TARGET_DIR").replace(laser, "$LASER"))
    result = subprocess.run(args, env=dict(os.environ, **(env or {})), text=True, capture_output=True)
    if rejected and not result.stdout.strip():
        raise RuntimeError(f"{cmd} produced no test results\n{result.stderr}")
    if bool(result.returncode) != rejected:
        raise RuntimeError(f"{cmd} returned {result.returncode}\n{result.stdout}\n{result.stderr}")
    if args[:2] == (laser, "test"):
        assert args[-1] == "--json"
        test_report.complete(json.loads(result.stdout), args[2:-1], rejected)
    return result.stdout+result.stderr if "test" in args and args[0]=="cargo" else result.stdout


def workspace(folder):
    # The root workspace also resolves unrelated Ibex Git packages.
    dest = work/folder
    members = ["host/svg-file","kernel/style","color","num","motion","kernel/schema","svg-parse"]
    for part in members+["kernel/tables"]:
        shutil.copytree(rust/part, dest/part)
    manifest = (rust/"Cargo.toml").read_text()
    text = '[workspace]\nresolver="2"\nmembers='+json.dumps(members)+'\n'
    text += "[workspace.package]"+manifest.split("[workspace.package]")[1].split("\n\n")[0]+"\n"
    text += "[profile.release]"+manifest.split("[profile.release]")[1].split("[profile.web]")[0]
    (dest/"Cargo.toml").write_text(text)
    shutil.copy(oracle/"Cargo.lock", dest)
    return dest


def cargo(folder, action, *args, env=None):
    return run("cargo", action, "--release", "--offline", "--locked",
               "--manifest-path", work/folder/"Cargo.toml", "--target-dir", Path(os.environ["CARGO_TARGET_DIR"])/folder, *args, env=env)


def stock_suites():
    # Cargo test also builds every example. Only the harness created
    # these files, and their stock answers have already been checked.
    examples=work/"stock/kernel/style/examples"
    original=rust/"kernel/style/examples"
    if original.exists() or not examples.is_dir():
        return suites(cargo,"stock",None,{})
    saved=work/"harvested_examples"
    examples.rename(saved)
    try:
        return suites(cargo,"stock",None,{})
    finally:
        saved.rename(examples)


def harvest():
    w = workspace("stock")
    prepare_generator(w)
    examples = w/"kernel/style/examples"
    examples.mkdir(exist_ok=True)
    shutil.copy(oracle/"harvest.rs", examples)
    # Private helper in the same source, outside the public Rust surface.
    style = (w/"kernel/style/src/style.rs").read_text()
    (examples/"pixel.inc").write_text("use exact_num::css_f64 as parse_css_number;\n"+re.search(
        r"(?ms)^pub\(crate\) fn parse_pixel_length.*?^}",style)[0]+"\n")
    data = cargo("stock","run","-p","exact-kernel-style","--example","harvest")
    data += cargo("stock","run","-p","exact-kernel-style","--example","errors")
    data += cargo("stock","run","-p","exact-kernel-style","--example","mask_cases")
    data += cargo("stock","run","-p","exact-kernel-style","--example","copy_cases")
    data += cargo("stock","run","-p","exact-kernel-style","--example","block_cases")
    data += cargo("stock","run","-p","exact-kernel-style","--example","diff_cases")
    stage["vector_sha256"] = hashlib.sha256(data.encode()).hexdigest()
    assert data and data == (oracle/"vectors.txt").read_text(), "Rust vector drift"
    generated = cargo("stock","run","-p","exact-kernel-style","--example","generator")
    assert generated and generated==(oracle/"schema_vectors.txt").read_text(), "Rust schema drift"
    stage["schema_vector_sha256"] = hashlib.sha256(generated.encode()).hexdigest()
    shutil.copy(oracle/"build_io.rs",examples)
    entry=(w/"kernel/style/build.rs").read_text()
    (examples/"entry.inc").write_text(entry[entry.index("fn main()"):])
    events=cargo("stock","run","-p","exact-kernel-style","--example","build_io")
    assert events and events==(oracle/"host_vectors.txt").read_text(), "build event drift"
    stage["host_sha256"]=hashlib.sha256(events.encode()).hexdigest()
    retained=cargo("stock","run","-p","exact-kernel-style","--example","relative_cases")
    assert retained and retained==(oracle/"relative_vectors.txt").read_text(), "Rust relative vector drift"
    stage["relative_sha256"]=hashlib.sha256(retained.encode()).hexdigest()
    data+=generated+events+retained
    groups = {}
    for row in data.splitlines():
        group, raw = row.split()
        groups.setdefault(group, []).append(bytes.fromhex(raw))
    stage["vectors"] = {key:len(rows) for key,rows in groups.items()}
    tests = {}
    for key, rows in groups.items():
        if key in ("validate","rowcode","codec","defaults","storage","driver","error","equality","input","masks","transfers","blocks","diff","relative"):
            tests[key] = generator_vectors(key,rows)
            continue
        payload = "".join("\\x%02x"%b for b in b"".join(rows))
        tests[key] = f'const KS_{key.upper()}: Slice[u8]=b"{payload}"\n'+(oracle/(key+".lsrk")).read_text()
    # Exercise the importer's capacity and invalid-input cases on the
    # same flat library as the stock answers and each seeded fault.
    tests["relative"] += Path("shared/oracle/relative_tests.lsrk").read_text().split("\n",1)[1]
    return tests


def source(files):
    parts = []
    for f in files:
        text = Path(f+".lsrk").read_text()
        parts.append(re.sub('^from .* import .*$', '', text, flags=re.M))
    return "\n".join(parts)+"\n"


def verify(path, arch):
    meta = json.loads(run(laser,"verify",path,"--lean","--target="+arch,"--json"))
    assert meta["ok"] and meta["lean_certify_ok"] and meta["verification_mode"]=="lean4"
    count = meta["lean_approved_sites"]
    stage[arch] = dict(approved=count, residual=meta["lean_total_sites"]-count,
                       functions=meta["total_fns"], verified=meta["verified_fns"])


def replay(body, cases):
    global stage
    stage = report["rung2"]
    stage["vectors"] = report["setup"]["vectors"]
    src = work/"replay.lsrk"
    src.write_text(body+"\n".join(cases.values()))
    result = json.loads(run(laser,"test",src,"--json"))
    assert result["ok"] and result["arms"]==arms and result["passed"]>=len(cases)
    stage.update(arms=arms,passed=result["passed"],refused=[])
    if scope:
        folder=Path(scope)/"oracle"
        runner=runpy.run_path(str(folder/"run.py"))
        group=writers.mutation_pass(folder,runner["code"](),runner["tests"](),run,laser,arms,work)
        stage["refused"]=[scope+"/"+name for name in group["refused"]]
        return
    focused = {}
    jobs = []
    with open(oracle/"mutations.tsv") as inputs:
        mutations = list(csv.reader(inputs,delimiter="\t"))
    for group,name,before,after in mutations:
        unit = {"tactic":"position_try","attempts":"position_try","pretty":"position_try","ratio":"ratio",
                "basis":"style_viewport","length":"style_viewport","diagnostic":"lib","validate":"build_validate","rowcode":"build_codec","codec":"build_codec","defaults":"build_defaults","debug":"debug","storage":"build_storage","templates":"build_templates","driver":"build_driver","dynamic":"build_dynamic","sections":"build_sections","error":"error","equality":"error_traits","traits":"error_traits","safe_area":"generated","input":"build_input","shape":"build_shape","ignore":"build_skip","retained":"build_value","host":"build_host","masks":"masks","transfers":"transfer","blocks":"blocks","diff":"diff","relative":"shared/linked/relative"}[group]
        original = source([unit])
        assert original.count(before)==1 and before!=after, (name,before)
        mutant = work/(group+"_"+name+".lsrk")
        changed = original.replace(before,after)
        fixture = cases[{"debug":"defaults","templates":"storage","dynamic":"driver",
                         "sections":"driver","shape":"input","ignore":"input","retained":"input","traits":"error"}.get(group,group)]
        if group not in focused:
            # A fault may introduce a new callee, e.g. num_css_f32.
            extras = "\n".join(a for g,_,_,a in mutations if g==group)
            isolated = focus(body,original,fixture+"\n"+extras)
            assert isolated.count(original)==1
            focused[group] = isolated
            # Always run the positive control before relying on a failure.
            control = work/(group+"_control.lsrk")
            control.write_text(isolated+fixture)
            passed = json.loads(run(laser,"test",control,"--json"))
            assert passed["ok"] and passed["arms"]==arms and passed["passed"]>0
        mutant.write_text(focused[group].replace(original,changed)+fixture)
        jobs.append((group+"/"+name,mutant))
    from refusals import negative
    for group in focused:
        subset=[job for job in jobs if job[0].startswith(group+"/")]
        stage["refused"].extend(negative("root/"+group,work,subset,run,laser,arms,stage))
    print(stage["vectors"],len(stage["refused"]),"mutations refused",flush=True)


def adapter_replay(env):
    # Reuse the oracle to compare the adapter directly, outside the test suites.
    # Exercise the exact same pixel forwarder that the patched module uses.
    examples = work/"integrated/kernel/style/examples"
    examples.mkdir(exist_ok=True)
    shutil.copy(oracle/"harvest.rs",examples)
    shutil.copy(oracle/"adapter/pixel.rs",examples/"pixel.inc")
    text = cargo("integrated","run","-p","exact-kernel-style","--example","harvest",env=env)
    text += cargo("integrated","run","-p","exact-kernel-style","--example","errors",env=env)
    text += cargo("integrated","run","-p","exact-kernel-style","--example","mask_cases",env=env)
    text += cargo("integrated","run","-p","exact-kernel-style","--example","copy_cases",env=env)
    text += cargo("integrated","run","-p","exact-kernel-style","--example","block_cases",env=env)
    text += cargo("integrated","run","-p","exact-kernel-style","--example","diff_cases",env=env)
    assert text==(oracle/"vectors.txt").read_text(), "Rust overlay vector drift"
    retained = cargo("integrated","run","-p","exact-kernel-style","--example","relative_cases",env=env)
    assert retained==(oracle/"relative_vectors.txt").read_text(), "Rust overlay relative drift"
    generated = cargo("integrated","run","-p","exact-kernel-style","--example","generator",env=env)
    assert generated==(oracle/"schema_vectors.txt").read_text(), "adapter generator drift"
    def generated_source(folder):
        log = cargo(folder,"build","-p","exact-kernel-style","--message-format=json",
                    env=env if folder=="integrated" else None)
        events = [json.loads(line) for line in log.splitlines()]
        artifacts = [Path(item["out_dir"])/"schema.rs" for item in events
                     if item["reason"]=="build-script-executed" and "exact-kernel-style" in item["package_id"]]
        assert len(artifacts)==1, artifacts
        return artifacts[0].read_bytes()
    code = generated_source("stock")
    assert code==generated_source("integrated") and b"fn validate_domain(" in code
    return dict(relative_cases=len(retained.splitlines()),generated_bytes=len(code),schema_sha256=hashlib.sha256(code).hexdigest(),
                generator_cases=len(generated.splitlines()),stderr_outputs=report["setup"]["vectors"]["diagnostic"],
                broken_stream=int(os.name=="posix"), lines=len(text.splitlines()),
                private_pixel_adapter=report["setup"]["vectors"]["length"])


def production(landed):
    assert Path("shared/types.lsrk").read_bytes()==Path("types.lsrk").read_bytes(), "frozen shared record drift"
    numeric = ["vendor/num/"+f for f in ["records","decimal","writer","lib","digits","text","utf8"]]
    body = source([base_text,"vendor/base/snapshot/007/libm/integral","vendor/base/snapshot/007/radix","vendor/base/snapshot/007/ignore","vendor/base/snapshot/007/pull"]+numeric+["types","words","position_try","ratio","style_viewport"])
    for directory in writers.entries():
        provider=directory/"provider.py"
        if provider.exists():
            body+=runpy.run_path(str(provider))["providers"](source)
    body += source(['shared/records','shared/comparison','shared/color','shared/props','shared/environment'])
    body += schema_provider()+source(["build_validate","build_codec","debug_data","debug","build_defaults","build_templates","build_storage","build_sections","build_dynamic","build_driver","generated","error_names","error","error_traits","build_shape","build_value","build_skip","build_input","build_host","masks","transfer","blocks","diff"]+landed+["lib"])
    return runpy.run_path("shared/vendor.py")["extend"](source,body)


def group_diagnostics(entries, folder):
    """Keep the traceback and changed inputs without the machine-specific work path."""
    for name, entry in entries.items():
        if entry["check"]=="failed":
            log=(folder/(name+".log")).read_text(errors="replace")
            entry["output"]=log.replace(str(folder),"$CARGO_TARGET_DIR/ks-build")[-8192:]


def check():
    global stage
    from snapshot import validate
    stage["base"] = validate()
    runpy.run_path("shared/oracle/color_api.py")["verify"]()
    runpy.run_path("shared/oracle/svg_api.py")["verify"]()
    for d in (abi,work/"stock",work/"integrated",work/"native"):
        if d.exists(): shutil.rmtree(d)
    abi.mkdir(parents=True)
    pin = os.environ.get("LASER_PIN") or os.environ["K_PIN"]
    report["compiler_pin"] = run("git","rev-parse","--verify",pin+"^{commit}").strip()
    if not standalone:
        report["rustc"] = run("rustc","--version").strip()
        assert report["rustc"].split()[1]==os.environ["RUSTUP_TOOLCHAIN"]
        assert report["rust_pin"]
        table_tool = work/"debug_data"
        run("rustc","--edition=2021","-O",oracle/"debug_data.rs","-o",table_tool)
        regenerated = run(table_tool).encode()
        assert regenerated == Path("debug_data.lsrk").read_bytes(), "Rust escape table drift"
        stage["debug_table_sha256"] = hashlib.sha256(regenerated).hexdigest()
    groups_ran = report["groups"] = {}
    landed = prepare(work, groups_ran, not (standalone or bench or scope))
    errors = [name for name,item in groups_ran.items() if item["check"]=="failed"]
    group_diagnostics(groups_ran, work)
    import shared
    stage['seams']=shared.waiting()
    stage['shared_imports']=shared.imports(work,run,laser,arms,not standalone and not bench)
    body = production(landed)
    if not standalone and not bench:
        stage['linked_consumers']=shared.linked(work,run,laser,arms,body)
    stage = report["rung1"]
    src = work/"style.lsrk"
    declared(body)
    src.write_text(body)
    stage["compiler_sha256"]=hashlib.sha256(Path(laser).read_bytes()).hexdigest()
    stage["sha256"] = hashlib.sha256(body.encode()).hexdigest()
    verify(src,"native64")
    native = work/"native"
    native.mkdir(exist_ok=True)
    for name in ("types","words","position_try"):
        shutil.copy(name+".lsrk",native)
    shutil.copy(base_text+".lsrk",native/"base_text.lsrk")
    graph = json.loads(run(laser,"check",native/"position_try.lsrk","--json"))
    assert graph["ok"] and graph["modules"]==4
    result = json.loads(run(laser,"build",native/"position_try.lsrk","--lean","--release",
                            "--emit-abi",native,"--static-lib",native/"libfallback.a","--json"))
    assert result["ok"] and result["verification_mode"]=="lean4"
    stage["native_imports"] = dict(modules=result["modules"],approved=result["lean_approved"],
                                   residual=result["lean_total"]-result["lean_approved"])
    layout = work/"layout"
    count, fields = consumers(layout)
    probe = layout/"layout.lsrk"
    built = json.loads(run(laser,"build",probe,"--release","--lean","--static-lib",layout/"liblayout.a",
                           "--emit-abi",layout,"--json"))
    assert built["ok"] and built["modules"]==5 and built["verification_mode"]=="lean4"
    details = stage["layouts"] = dict(records=count,fields=fields,approved=built["lean_approved"],
                                      residual=built["lean_total"]-built["lean_approved"])
    layout_wasm = layout/"layout.wasm"
    run(laser,"build",probe,"--release","--lean","--target=wasm32","-o",layout_wasm,"--json")
    if not standalone and not bench:
        details["wasm"]=json.loads(run("node",oracle/"wasm.mjs",layout_wasm))
        tested = json.loads(run(laser,"test",probe,"--json"))
        assert tested["passed"]==1 and tested["arms"]==arms
        provider = layout/"probe.lsrk"
        original = provider.read_text()
        try:
            provider.write_text(original.replace("v.first==1 and v.count==2","v.first==1 and v.count==3",1))
            refused = json.loads(run(laser,"test",probe,"--json",rejected=True))
            assert refused["failed"]==1 and refused["arms"]==arms
        finally:
            provider.write_text(original)
        details.update(passed=1,refused=1)
    run(laser,"build",src,"--release","--lean","--emit-abi",abi,
        "--static-lib",abi/"libstyle.a","--json")
    if standalone:
        run(laser,"build",src,"--release","--lean","--target=wasm32","-o",work/"style.wasm","--json")
        return
    assert rust is not None, "set RUST_TREE to the Exact3 source tree"
    stage = report["setup"]
    this=sys.modules[__name__]
    storage=Path('storage/oracle')
    runpy.run_path(str(storage/'target.py'))['select'](this)
    cases = harvest()
    if not bench:
        writers.install(work/"stock")
        bypass.instrument(abi/"style.rs")
        answers=runpy.run_path(str(storage/'answers.py'))
        answers['instrument'](abi/'style.rs')
    run("rustc","-O","--edition=2021","--crate-name","laser_style","--crate-type","rlib",
        abi/"style.rs","-Lnative="+str(abi),"-lstatic=style","--out-dir",abi)
    flags = f"-Ldependency={abi} --extern=laser_style={abi}/liblaser_style.rlib"
    env = dict(RUSTFLAGS=flags,RUSTDOCFLAGS=flags)
    if not bench:
        with writers.reference(work/"stock"):
            cases.update(writers.compare(cargo,"stock",stage))
            writers.generated(cargo,work/"stock",stage,env)
            shared.generated(cargo,work/"stock",stage,env)
            compare_rows=runpy.run_path(str(storage/'storage_stress.py'))['compare_rows']
            stage['storage_rounds']=compare_rows(this,env)
        replay(body, cases)
        stage = report["wasm32"]
        verify(src,"wasm32")
        for module in ["style","replay"]:
            wasm = work/(module+".wasm")
            run(laser,"build",work/(module+".lsrk"),"--release","--lean","--target=wasm32","-o",wasm,"--json")
            stage[module+"_bytes"]=wasm.stat().st_size
        stage["tests"]=json.loads(run("node",oracle/"wasm.mjs",work/"replay.wasm"))
        assert len(stage["tests"])==report["rung2"]["passed"]
    stage = report["rung3"]
    integrated = workspace("integrated")
    prepare_generator(integrated)
    overlay(integrated,not bench)
    writers.install(integrated,True)
    if bench:
        benchmark(work,cargo,env,report)
    else:
        stage["files"] = ["src/generated.rs (SafeArea::bits, patch, clear, copy and changed rows)","src/error.rs (From, Debug, Display and equality)","build.rs (input, generate, requests)","build/validate.rs","build/codec.rs","build/rare.rs","build/cold.rs","src/position_try.rs","src/ratio.rs","src/style/viewport.rs","src/style.rs (parse_pixel_length)"]
        stage["stock"]=stock_suites()
        stage["parse_calls"]={}
        stage["row_calls"]={}
        stage["overlay"]=suites(cargo,"integrated",env,stage["parse_calls"],stage["row_calls"])
        assert stage["stock"]==stage["overlay"]
        assert all(stage["parse_calls"]["exact-kernel-style"].values())
        assert sum(stage["parse_calls"]["exact-svg-file"].values())>0
        inherited=cargo("integrated","run","-p","exact-kernel-style","--example","typed_inherited",env=env)
        assert inherited==Path("shared/oracle/equivalence.txt").read_text()
        stage["inherited_child_pairs"]=len(inherited.splitlines())
        stage["adapter_replay"] = adapter_replay(env)
        import regressions
        stage["regressions"]=regressions.audit(cargo,run,work,env)
        stage["dependent"]=regressions.dependent(cargo,run,work,env)
        stage["files"]+=["tests/grammar_and_recursion.rs","src/lib.rs (diagnostic)"]
        writers.compare(cargo,"integrated",stage,env)
        stage["tree_sessions"]=runpy.run_path("tree/oracle/sessions.py")["compare"](cargo,work,env)
        probes=["harvest","errors","mask_cases","copy_cases","diff_cases","relative_cases","generator","typed_inherited"]
        for directory in writers.entries():
            probes.append(directory.parent.name)
            stage["files"].extend(row["rust_path"]+" (see group coverage)" for row in csv.DictReader(open(directory.parent/"coverage.csv")) if row["status"]!="untouched")
        # Scan installed Rust, including the schema adapters, and the
        # generated style code. Python replacement strings also contain
        # calls that were deliberately removed from the installed crate.
        sources=[p for p in (integrated/"kernel").rglob("*") if p.suffix in (".rs",".inc")]
        sources.extend((target/"integrated/release/build").glob("exact-kernel-style*/**/out/*.rs"))
        assert any(p.name=="forwarded.rs" for p in sources)
        required=set(re.findall(r"(?:k|laser_style)::(ks_\w+)\(", "\n".join(p.read_text() for p in sources)))
        stage["skipped_calls"]=bypass.audit(work,target,run,abi,probes,required)
        stage['changed_storage_answers']=answers['audit'](target,(storage/'vectors.txt').read_bytes())
        print("overlay",stage["overlay"])
        if errors:
            raise RuntimeError("group checks failed: "+", ".join(errors))
        if not scope:
            publish_joined(report)


if __name__=="__main__":
    try:
        check()
    except Exception as e:
        report["failures"].append(repr(e))
        raise
    finally:
        if not standalone:
            path = Path("baseline.json" if bench else "evidence.json")
            if scope: path=Path(scope)/path
            path.write_text(json.dumps(report,indent=2)+"\n")
