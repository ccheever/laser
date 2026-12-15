"""Check one engine group against private and public Rust entry points."""
import hashlib
import json
import os
import platform
import re
import runpy
import struct
import sys
from run import commands, compiler_pin, here, laser, literal, run, rust_pin, scratch, test
from workspace import prepare
from groups import members, fragment
from integrate import suite


def record(plan):
    dest = prepare("recording")
    base = dest / "text/engine/src"
    if "observe" in plan: plan["observe"](base)
    for tag, relative in plan["probes"].items():
        path = base / relative
        with path.open("a") as f:
            f.write("\n#[cfg(test)]\n#[test]\nfn te_record_"+tag+"() {\n")
            f.write('let mut data=Vec::<u8>::new();\n')
            f.write('let mut emit=|values:&[u32]| { data.extend((values.len() as u32).to_le_bytes()); for v in values {data.extend(v.to_le_bytes())} };\n')
            f.write((folder / (tag+".rs")).read_text())
            f.write('\nstd::fs::write(std::path::Path::new(env!("TMPDIR")).join("'+tag+'.bin"),data).unwrap();\n}\n')
    log = run("cargo", "test", "--locked", "--offline", "--target-dir", scratch/"probe_target", "-p", "exact-text", "--lib", "te_record_", cwd=dest)
    assert f"test result: ok. {len(plan['probes'])} passed" in log


def replay(plan):
    body = (folder / "replay.lsrk").read_text()
    vectors, digests = {}, {}
    for tag in plan["probes"]:
        data = (scratch/(tag+".bin")).read_bytes()
        digests[tag] = hashlib.sha256(data).hexdigest()
        chunks = [b""]
        p = n = 0
        while p < len(data):
            size = struct.unpack_from("<I",data,p)[0]*4+4
            if chunks[-1] and len(chunks[-1])+size>7000: chunks.append(b"")
            chunks[-1] += data[p:p+size]
            p += size
            n += 1
        assert p==len(data) and n>0
        vectors[tag] = n
        for i,chunk in enumerate(chunks):
            body += (f"\n@export_abi\nfn test_te_{tag}_{i}() -> bool:\n\tfacets no_gc, fuel\n"
                     f"\tlet data={literal(chunk)}\n\tvar pos: u32=0\n\twhile pos<data.len:\n"
                     f"\t\tlet size=data.read_u32_le(pos)*4\n\t\tpos+=4\n\t\tlet rest=data.tail(pos)\n"
                     f"\t\tif not te_check_{tag}(rest.take(size)): return false\n\t\tpos+=size\n\treturn pos==data.len\n")
    return body, vectors, digests


def build(source):
    path = scratch/"engine.lsrk"
    path.write_text(source)
    checks = {}
    for target in ("native64","wasm32"):
        v = json.loads(run(laser,"verify",path.name,"--target="+target,"--lean","--json"))
        assert v["ok"] and v["lean_certify_ok"] and v["counterexamples"]==0, v
        approved = v["lean_approved_sites"]
        checks[target] = dict(approved=approved,residual=v["lean_total_sites"]-approved)
        output = ["--emit-abi","native"] if target=="native64" else ["-o","engine.wasm"]
        run(laser,"build",path.name,"--target="+target,"--lean","--release",*output)
    return checks


def integrate(plan):
    stock = prepare("stock")
    staged = prepare("integrated")
    plan["stage"](staged/"text/engine/src")
    import runtime_calls
    runtime_calls.instrument()
    run("clang","-std=c11","-O3","-ffp-contract=off","-c","native/engine.c","-o","engine.o")
    run("ar","rcs","libengine.a","engine.o")
    run("rustc","--crate-type=rlib","--crate-name","engine_k","--edition=2021","-O",
        "-L","native=.","-l","static=engine","native/engine.rs","-o","libengine_k.rlib")
    results = {}
    for package in ("exact-text","exact-text-balance"):
        ref = suite(run, stock, package)
        got = suite(run, staged, package, True, only_engine=True)
        assert got==ref
        results[package] = got
    if plan.get("release_cases"):
        ref = suite(run,stock,"exact-text",hourly=True)
        got = suite(run,staged,"exact-text",True,hourly=True,only_engine=True)
        assert got==ref
        results["hourly"]=got
    return results


def main(name, mode):
    global folder
    folder = here / name / "oracle"
    plan = runpy.run_path(str(folder / "stage.py"))
    evidence = folder.parent / "evidence.json"
    if mode=="full": evidence.write_text('{"ok":false}\n')
    pin = compiler_pin()
    rustc = run("rustc","--version").strip()
    assert rustc.startswith("rustc 1.100.1 ")
    if mode in ("full","record"): record(plan)
    if mode=="record": return
    source = "\n".join(fragment(here/p) for p in plan.get("support", []))+"\n"
    source += "\n".join(fragment(p) for p in members(name))+"\n"
    body, counts, digests = replay(plan)
    print(name,counts,flush=True)
    probes = plan["mutations"]
    for key,old,new in probes:
        assert source.count(old)==1,(key,source.count(old))
    if "fn base_m_mod(" in source:
        from assemble import link_contracts
        plain = test(source+body,"plain")
        source = link_contracts(source)
    passed = test(source+body,"cases")
    if "fn base_m_mod(" in source: assert passed==plain
    if mode=="test": return
    replay_commands = commands.copy()
    if "platform_error" in plan: platform_result=plan["platform_error"](scratch)
    commands.clear()
    proof = build(source)
    run(laser,"build","cases.lsrk","--target=wasm32","--lean","--release","-o","replay.wasm")
    wasm = int(run("node",here/"oracle/wasm.mjs"))
    check = dict(lean=proof,wasm=wasm,commands=commands.copy())
    commands.clear()
    refused = {}
    if mode!="link":
        for key,old,new in probes:
            refused[key]=test(source.replace(old,new)+body,key,True)
    differential = dict(commands=replay_commands+commands,passed_per_arm=passed,mutations_refused=refused,
                        vectors=counts,sha256=digests)
    commands.clear()
    if "platform_error" in plan: differential["platform"]=platform_result
    tests = integrate(plan)
    import runtime_calls
    extra = runtime_calls.extra(run,scratch/"stock",scratch/"integrated",True) if name=="itemize" else {}
    if (folder/"faults.py").exists():
        from integrate import flags_for
        extra["faults"] = runpy.run_path(str(folder/"faults.py"))["check"](run,commands,scratch/"integrated",flags_for(True))
    integration = dict(extra=extra,native=runtime_calls.audit([name]),commands=commands.copy(),tests=tests,bypassed=plan["bypassed"])
    assert compiler_pin()==pin
    if mode=="full":
        evidence.write_text(json.dumps(dict(ok=True,group=name,compiler_pin=pin,rust_pin=rust_pin,rustc=rustc,
            host=platform.platform(),rungs={"1":check,"2":differential,"3":integration}),indent=2)+"\n")
    print(name,counts,passed,len(refused),wasm,tests)


if __name__=="__main__":
    main(sys.argv[1],sys.argv[2] if len(sys.argv)>2 else "full")
