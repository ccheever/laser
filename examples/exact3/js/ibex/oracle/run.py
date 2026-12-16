"""Rebuild from pinned sources. Keep generated code and test work in scratch."""
import hashlib
import json
import os
import platform
import re
import shlex
import shutil
import subprocess
import sys
from pathlib import Path

import audit
import cases
import deps
import directed
import prepare
import observe
import results
import repository
import writer_check
import mutate
import sweep
from prepare import rust_tree, work, overlay

subset = set(sys.argv[2:]) if sys.argv[1:2]==["probe"] else set()
laser = os.environ["LASER"]
abi = work / ("replay-abi" if sys.argv[1:] else "native")
source = work / "ibx.lsrk"
report = dict(rust_pin=os.environ["EXACT3_PIN"],
              rustc=subprocess.check_output(["rustc","--version"],text=True).strip(),
              base=deps.base_snapshot(),
              compiler_pin=os.environ["K_PIN"],
              compiler_sha256=hashlib.sha256(Path(shutil.which(laser)).read_bytes()).hexdigest(),
              wasm_linker=subprocess.check_output(["wasm-ld","--version"],text=True).strip(),
              host=platform.platform(), scope="Only the K paths named in coverage.csv")
phase = report["rung1"] = dict(commands=[])
cargo = ["cargo", "test", "--offline", "--locked", "-p", "exact-js-ibex"]


def run(*args, cwd=None, expected=0):
    cmd = shlex.join(list(map(str, args))).replace(str(work), "$CARGO_TARGET_DIR/ibx-check").replace(laser, "$LASER")
    if cwd:
        cmd = f"(cd {str(cwd).replace(str(work), '$CARGO_TARGET_DIR/ibx-check')} && {cmd})"
    phase["commands"].append(cmd)
    print(cmd, flush=True)
    proc = subprocess.run(args, cwd=cwd, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    if proc.returncode != expected:
        (work/"last-failure.log").write_text(proc.stdout)
        if "verify" in args and proc.stdout.startswith("{"):
            print(json.loads(proc.stdout).get("certification_errors"),flush=True)
        raise RuntimeError(proc.stdout[-4000:])
    return proc.stdout


def sha(b):
    return hashlib.sha256(b).hexdigest()


def build(body):
    audit.self_test()
    phase["audit"]=audit.scan(body)
    source.write_text(body)
    phase["sha256"] = sha(source.read_bytes())
    for target in ["native64", "wasm32"]:
        v = json.loads(run(laser, "verify", source, "--lean", "--target="+target, "--json"))
        assert v["ok"] and v["lean_certify_ok"]
        a = v["lean_approved_sites"]
        phase[target] = dict(approved=a, residual=v["lean_total_sites"]-a)
    if abi.exists():
        shutil.rmtree(abi)
    run(laser, "build", source, "--release", "--lean", "--emit-abi", abi,
        "--static-lib", abi/"libibx.a")


def bench():
    rust = rust_tree()/"js/ibex/src"
    writer_check.extract(rust,work)
    shutil.copy("oracle/bench.rs", work)
    os.environ.update(K_ABI=str(abi/"ibx.rs"), SHIPPING=str(rust/"wire/strings.rs"),
                      ADAPTER=str(Path("oracle/adapter/strings.rs").resolve()))
    run("rustc", "--edition=2024", "-O", work/"bench.rs", "-L", abi, "-lstatic=ibx",
        "-o", work/"bench_text")
    result = run(work/"bench_text")
    print(result, end="")
    (work/"paired.txt").write_text(result)


def replay(name, body, tests, mutations):
    src = work/(name+".lsrk")
    wasm = work/(name+".wasm")
    src.write_text(body + tests)
    checked=audit.scan(body+tests)
    v = json.loads(run(laser, "test", src, "--json", "--native-timeout-ms", "3600000"))
    results.complete(v,src)
    assert v["ok"] and v["passed"] == tests.count("pub fn test_ibx_") > 0
    assert sorted(v["arms"]) == ["native-asan-ubsan", "native-o3", "pilot"]
    run(laser, "build", src, "--lean", "--release", "--target=wasm32", "--wasm-ld-arg", f"-zstack-size={audit.STACK}", "-o", wasm)
    assert int(run("node", "oracle/wasm.js", wasm).split()[-1]) == v["passed"]
    if name == "wire": run("node","oracle/wire_limit.js",wasm)
    if name == "payloads": run("node","oracle/label_rows.js",wasm)
    if name == "names": run("node","oracle/name_rows.js",wasm)
    if name == "text": run("node","oracle/text_limit.js",wasm)
    phase[name] = dict(audit=checked,arms=v["arms"], passed=v["passed"], wasm_passed=v["passed"],
                       replay_sha256=sha(src.read_bytes()), rejected=[])
    program, groups = directed.batch(name, body, mutations)
    mutant = work/(name+"_mutants.lsrk")
    mutant.write_text(program)
    verdict = json.loads(run(laser, "test", mutant, "--json", "--native-timeout-ms", "3600000", expected=1))
    results.complete(verdict,mutant)
    phase[name]["failing_tests"] = directed.check(verdict,groups)
    phase[name]["rejected"] = [[old,new] for old,new,_ in mutations]
    phase[name]["mutant_sha256"] = sha(mutant.read_bytes())


def compare_vector(fresh, committed):
    if fresh.read_bytes() != committed.read_bytes():
        raise ValueError(f"Rust output {fresh} differs from {committed}")


def strings(body):
    path = work/"cases"
    if sys.argv[1:] != ["replay"]:
        os.environ["IBX_PAUSED_TRACE"]=str(work/"paused.stock")
        (work/"paused.stock").unlink(missing_ok=True)
        os.environ.pop("IBX_PAUSED_SEED",None)
        prepare.harvest()
        prepare.extra_harvest(extra)
        prepare.local_trace()
        os.environ['IBX_LOCAL_TRACE']=str(work/'local.stock')
        (work/'local.stock').unlink(missing_ok=True)
        for name in extra:
            destination=work/(name+'_cases.lsrk')
            destination.unlink(missing_ok=True)
            os.environ['IBX_'+name.upper()]=str(destination)
        (work/"wire_cases.lsrk").unlink(missing_ok=True)
        path.unlink(missing_ok=True)
        os.environ["IBX_WIRE"] = str(work/"wire_cases.lsrk")
        os.environ["IBX_CASES"] = str(path)
        log = run(*cargo, "--all-features", "--lib", "harvest", "--", "--test-threads=1", cwd=overlay)
        harvested=totals(log)[0]
        assert harvested and (work/'local.stock').stat().st_size
        if not subset:
            phase["stock_profiles"]=counter_profiles("stock")
            generated()
        # Replay only vectors reproduced by the stock Rust run.
        for name in extra + ["wire"]:
            compare_vector(work/(name+"_cases.lsrk"), Path("oracle",name+"_cases.txt"))
        compare_vector(path, Path("oracle/writer.bin"))
    else:
        path = Path("oracle/writer.bin")
    data = path.read_bytes()
    inputs = [s.replace("    ", "\t") for s in cases.vectors(data)]
    assert inputs
    phase.update(writer_inputs=len(inputs), writer_limits=3*len(inputs), rust_tests=0 if sys.argv[1:] == ["replay"] else harvested,
                 vectors_sha256=sha(data))
    helper = Path("oracle/replay.lsrk").read_text()
    small = helper + ''.join(inputs[:12]+inputs[74:81]+inputs[83:85])
    mutations = [(a,b,small) for a,b in [
        ("0xff80ff80ff80ff80","0xff00ff00ff00ff00"),("return 0xfffd","return 0xfffc"),("dst[start]=2","dst[start]=3"),
        ("as_u64(size)>left","as_u64(size)>=left"),("bound-=16","bound-=15"),("if not wide: return as_u32(raw[i])",
          "if not wide: return as_u32(raw[i])&127")]]
    if not subset: replay("text", body, helper+''.join(inputs), mutations)


def generated():
    prepare.generated(abi)
    # All stock Rust implementations remain present. The very same gate
    # must reject this configuration even though every Rust assertion passes.
    trace = observe.start(abi)
    args = [*cargo,"--config","profile.test.package.exact-js-ibex.opt-level=2","--all-features","--lib"]
    stock = run(*args, "wire::string_tests::", cwd=overlay)
    passed = totals(stock)[0]
    assert passed and not any(trace.iterdir())
    try:
        observe.check(trace)
    except RuntimeError as error:
        assert 'missing runtime K calls' in str(error)
        phase['rust_only_rejected'] = dict(stock_passes=passed,observed_calls=0)
    else:
        raise AssertionError("accepted the Rust-only adapter")
    log = run(*args, "differential::", "--", "--nocapture", "--test-threads=1", cwd=overlay)
    (work/"differential.log").write_text(log)
    observations = re.findall(r"IBX_GENERATED (\w+) (\d+) (\d+)",log)
    compared = {name:dict(success=int(ok),refused=int(err)) for name,ok,err in observations}
    assert set(compared)=={"message","reply_fault","latin1","utf16","list","typed","origin","section_end",
                             "sensitive","app_source","signature","local_op","name_table","location",
                             "read_byte","read_count","read_number","read_str","read_list","read_tag","receiver","fraction_digits","method"}
    assert all(sum(item.values())>=1_000_000 for item in compared.values())
    granted, denied = map(int, re.search(r"IBX_ORIGIN_GRANTS (\d+) (\d+)",log).groups())
    assert granted+denied==sum(compared["origin"].values())
    blocks = re.search(r"IBX_BLOCKS (\d+) (\d+)",log)
    matched, short = map(int, blocks.groups())
    assert matched == 2*short and short > 0
    phase["differential"]=dict(utf16_blocks=dict(success=matched, refused=short),tests=totals(log)[0],comparisons=compared,
        grant_decisions=dict(granted=granted,denied=denied),
        header_refusals_before_k=int(re.search(r"IBX_HEADER_REFUSALS (\d+)",log)[1]),
        generator_sha256=sha(Path("oracle/generated.rs").read_bytes()),
        method_generator_sha256=sha(Path("oracle/generated_methods.rs").read_bytes()),
        numeric_generator_sha256=sha(Path("oracle/generated_numeric.rs").read_bytes()),
        reader_generator_sha256=sha(Path("oracle/generated_reader.rs").read_bytes()),
        name_generator_sha256=sha(Path("oracle/generated_names.rs").read_bytes()),
        local_generator_sha256=sha(Path("oracle/generated_local.rs").read_bytes()))
    print("generated",compared,flush=True)


def totals(log):
    counts=re.findall(r"test result: ok\. (\d+) passed; 0 failed; (\d+) ignored",log)
    assert counts
    return [sum(map(int,col)) for col in zip(*counts)]


def counter_profiles(kind):
    observed=[]
    for checked,debug in [("true","false"),("false","true")]:
        trace=work/f"overflow-{checked}.{kind}"
        trace.unlink(missing_ok=True)
        os.environ.update(IBX_COUNTER_TRACE=str(trace),IBX_CHECKED=checked)
        package="profile.test.package.exact-js-ibex."
        log=run(*cargo,"--config",package+"overflow-checks="+checked,
                "--config",package+"debug-assertions="+debug,
                "--all-features","--lib","counter_profiles_only","--","--nocapture",cwd=overlay)
        (work/f"overflow-{checked}.{kind}.log").write_text(log)
        assert totals(log)[0] and "counter_profiles_only" in log and trace.stat().st_size
        if kind=="adapted":
            assert trace.read_bytes()==trace.with_suffix(".stock").read_bytes()
        observed.append(dict(overflow_checks=checked,debug_assertions=debug,passed=totals(log)[0],
                             trace_sha256=sha(trace.read_bytes())))
    return observed


def integration():
    prepare.adapt(abi)
    trace=observe.start(abi)
    for crate in ["exact-js-ibex","exact-android-session"]:
        args = ["cargo","test","--offline","--locked","-p",crate,"--no-fail-fast"]
        if crate=="exact-js-ibex":
            args.append("--all-features")
        else:
            args.extend(["--features","ibex-carrier,delivery"])
        log = run(*args,cwd=overlay)
        (work/(crate+".log")).write_text(log)
        passed,ignored=totals(log)
        assert passed
        phase[crate]=dict(passed=passed, ignored=ignored)
        print(crate,passed,ignored,flush=True)
    phase["suite_calls"]=sorted(x.name for x in trace.iterdir())
    assert {"ibx_string","ibx_reservation"}<=set(phase["suite_calls"])
    # Exercise projections not reached by stock tests. Regenerate in a
    # distinct file and require byte-for-byte agreement with stock Rust.
    supplemental=["intl","capsec_carriers","runtime","local_calls"]
    os.environ["IBX_PAUSED_TRACE"]=str(work/"paused.adapted")
    (work/"paused.adapted").unlink(missing_ok=True)
    prepare.extra_harvest(supplemental, adapted=True)
    prepare.local_trace(adapted=True)
    observe.challenge(abi)
    os.environ['IBX_LOCAL_TRACE']=str(work/'local.adapted')
    (work/'local.adapted').unlink(missing_ok=True)
    for name in supplemental:
        os.environ['IBX_'+name.upper()]=str(work/(name+"_adapted.txt"))
        Path(os.environ['IBX_'+name.upper()]).unlink(missing_ok=True)
    log=run(*cargo,"--all-features","--lib","harvest","--","--nocapture","--test-threads=1",cwd=overlay)
    (work/"supplemental.log").write_text(log)
    published,discarded,traps=map(int,re.search(r"IBX_PUBLICATION (\d+) (\d+) (\d+)",log).groups())
    reader_probes=int(re.search(r"IBX_READER_PUBLICATION (\d+)",log)[1])
    phase["reader_probes"]=reader_probes
    retained=set(re.findall(r"IBX_STORAGE (\w+)",log))
    assert retained=={"diagnostic","host","intl","local","actor","meter","lookup"},retained
    phase["storage_probes"]=sorted(retained)
    assert published==12 and discarded==8 and traps==4 and reader_probes==3
    phase["publication"]=dict(matched=published,discarded_rejected=discarded,traps_exposed=traps)
    for name in supplemental:
        assert (work/(name+"_adapted.txt")).read_bytes()==Path("oracle",name+"_cases.txt").read_bytes(),name
    assert (work/'local.stock').read_bytes()==(work/'local.adapted').read_bytes()
    phase["supplemental"]=dict(modules=supplemental+["local_trace"],passed=totals(log)[0],
        local_trace_sha256=sha((work/'local.stock').read_bytes()))
    paused=(work/"paused.stock").read_bytes()
    assert paused and paused==(work/"paused.adapted").read_bytes()
    assert "shared_harvest::paused_workers ... ok" in log
    phase["paused_calls"]=dict(trace_sha256=sha(paused),events=len(paused.splitlines()))
    phase["all_calls"]=observe.check(trace)
    rejected=[]
    for seed,expected in [("dispatch","K sent an unknown inner ID"),
                          ("root","K selected a missing paused call"),
                          ("inner","unknown or duplicate provider completion")]:
        os.environ["IBX_PAUSED_SEED"]=seed
        os.environ["IBX_LOCAL_CALLS"]=str(work/"paused-seed.lsrk")
        os.environ["IBX_PAUSED_TRACE"]=str(work/"paused-seed.log")
        log=run(*cargo,"--all-features","--lib","paused_workers","--","--nocapture",cwd=overlay,expected=101)
        assert "shared_harvest::paused_workers" in log and "1 failed" in log and expected in log,log[-1500:]
        rejected.append(seed)
    del os.environ["IBX_PAUSED_SEED"]
    phase["paused_calls"]["rejected"]=rejected
    phase["adapted_profiles"]=counter_profiles("adapted")
    assert phase["adapted_profiles"]==report["rung2"]["stock_profiles"]
    phase["negative_controls"]=observe.reject_missing(phase["all_calls"])
    phase["coverage"]=audit.coverage(rust_tree(),overlay,observe.required_calls())
    phase["manifest_sha256"]=sha(Path("oracle/calls.tsv").read_bytes())


body = Path("strings.lsrk").read_text()
combined = Path("vendor/base/text.lsrk").read_text()+body+Path("wire.lsrk").read_text()
core=combined
extra=["actor","lib","host","capsec","capsec_carriers","turn_host","runtime","carrier","local","intl","web_events","typed","response","origins","names","reader","telemetry","bindings","methods","payloads"]
extra.append("local_calls")
components = {name:mutate.source(name) for name in extra}
components["host"] = deps.crypto()+components["host"]
components["origins"]=deps.origins()+components["origins"]
combined += ''.join(components.values())
build(combined)
if sys.argv[1:]==["build"]:
    print(json.dumps(phase,indent=2))
elif sys.argv[1:]==["bench"]:
    bench()
else:
    phase = report["rung2"] = dict(commands=[])
    strings(body)
    wire_cases = Path("oracle/wire_cases.txt").read_text()
    if Path("oracle/wire.lsrk").is_file():
        wire_cases = Path("oracle/wire.lsrk").read_text()+wire_cases
    if not subset: replay("wire", core, wire_cases, [
        ("if d==0: break","if true: break",wire_cases),
        ("if d==64:", "if d==63:",wire_cases),
        ("==2047: return 3","==2046: return 3",wire_cases),
        ("count>67108864","count>=67108864",wire_cases),
        ("count<=IBX_MAX","count<IBX_MAX",wire_cases),
        ("!=2047","!=2046",wire_cases),
        ("if target>limit: return limit","if target>limit: return target",wire_cases),
        ("state[0]&1023","state[0]&511",wire_cases),
        ("48+as_u8(v%10)","49+as_u8(v%10)",wire_cases),
        ("shaped and arity!=count","shaped and arity==count",wire_cases),
        ("cursor[0]<count","cursor[0]<=count",wire_cases),
        ("if not ok: return 5","if not ok: return 4",wire_cases),
        ("shape==1: return 9","shape==1: return 8",wire_cases),
        ("count>1024: return 1024","count>1024: return 1025",wire_cases)])
    for name in extra:
        if subset and name not in subset: continue
        vs=Path("oracle/"+name+"_cases.txt").read_text()
        if Path("oracle",name+".lsrk").is_file(): vs=Path("oracle",name+".lsrk").read_text()+vs
        changes=[row.split("\t") for row in Path('oracle/mutations.tsv').read_text().splitlines()]
        prefix = core if name in ("host","capsec","actor","local","reader") else ""
        if name in ("carrier","runtime","intl","lib","typed","origins","names"):
            prefix=Path("vendor/base/text.lsrk").read_text()
        if name=="payloads": prefix=components["turn_host"]
        if name=="methods": prefix=deps.methods()
        edits=[(a,b,vs) for key,a,b in changes if key==name]
        assert edits and all(a in components[name] and a not in prefix for a,_,_ in edits),name
        replay(name,prefix+components[name],vs,edits)
    if not subset:
        # Compile a real consumer against the published modules, including
        # Apple’s original worker table and one-shot completion functions.
        client=work/"apple_client"
        client.mkdir(exist_ok=True)
        inputs={}
        for file in ("../../apple/types.lsrk","../../apple/shared/jobs.lsrk",
                     "../../apple/shared/completions.lsrk","shared/local_calls.lsrk","oracle/apple_client.lsrk"):
            target=client/Path(file).name
            shutil.copyfile(file,target)
            inputs[file]=sha(target.read_bytes())
        entry=client/"apple_client.lsrk"
        verdict=json.loads(run(laser,"test",entry,"--json","--native-timeout-ms","3600000"))
        results.complete(verdict,entry)
        assert verdict["ok"] and verdict["passed"]==1
        # Linked arena loans require the compiler's default Wasm linker arguments.
        wasm=entry.with_suffix(".wasm")
        run(laser,"build",entry,"--lean","--release","--target=wasm32","-o",wasm)
        assert run("node","oracle/wasm.js",wasm).strip()=="Wasm tests 1"
        phase["apple_client"]=dict(passed=1,wasm_passed=1,arms=verdict["arms"],inputs=inputs)
        phase["sample_index"]=sweep.verify()
    phase = report["rung3"] = dict(commands=[])
    if subset:
        assert subset<=set(extra)
        prepare.adapt(abi)
        log = run(*cargo, "--all-features", "--lib", cwd=overlay)
        print(log.split("test result: ")[-1])
    elif not sys.argv[1:]:
        phase["writer_adapter"]=writer_check.check(rust_tree()/"js/ibex/src",work,abi,run,core)
        integration()
        report["repository"] = repository.check(work)
    destination = work/("replay.json" if sys.argv[1:] else "evidence.json")
    temporary = destination.with_suffix(".tmp")
    temporary.write_text(json.dumps(report,indent=2)+"\n")
    temporary.replace(destination)
    print("Wrote", destination)
