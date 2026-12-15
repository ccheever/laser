from typed import typed_case
from continuations import probes
from join import joined
import verify
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import sys

work = Path(os.environ["TMPDIR"]).resolve()
tree = work / "exact3"
laser = os.environ["LASER"]
mode = sys.argv[1:]
native = os.environ.copy()
if os.environ.get("AT_SDKROOT"):
    native["SDKROOT"] = os.environ["AT_SDKROOT"]
def run(args, cwd=work, env=None):
    result = subprocess.run(args, cwd=cwd, text=True, capture_output=True, env=env)
    if result.returncode:
        print(result.stdout[-2500:], result.stderr[-2500:])
        if "--message-format=json" in args:
            for v in map(json.loads,result.stdout.splitlines()):
                if v["reason"]=="compiler-message" and v["message"]["level"]=="error":
                    print(v["message"]["rendered"])
        raise SystemExit(result.returncode)
    return result.stdout + (result.stderr if args[0] == laser else "")

def workspace():
    root = Path(os.environ["RUST_TREE"]).resolve()
    if root==tree.resolve() or root in tree.resolve().parents:
        raise ValueError('RUST_TREE and scratch must be separate')
    if not tree.exists():
        shutil.copytree(root, tree, symlinks=True, ignore=shutil.ignore_patterns(".git", "target"))
        run(["git", "init", "-q"], tree)
    src = tree / "apple/tool/src"
    (src.parent/"build.rs").unlink(missing_ok=True)
    for name in ("failure.rs", "main.rs", "lib.rs", "selection.rs", "selection/canvas.rs"):
        shutil.copyfile(root / "apple/tool/src" / name, src/name)
    examples = src.parent / "examples"
    examples.mkdir(exist_ok=True)
    from inputs import commands
    (examples/"diagnostic_args.json").write_text(json.dumps(commands(src)))
    shutil.copyfile("oracle/qualification_control.rs",examples/"diagnostic_control.inc")
    shutil.copyfile("oracle/path_generated.rs",examples/"diagnostic_path.inc")
    shutil.copyfile("oracle/decode_generated.rs",examples/"diagnostic_random.inc")
    shutil.copyfile("oracle/dispatch.rs",examples/"diagnostic_dispatch.inc")
    shutil.copyfile("oracle/adapter/fields.rs", examples/"diagnostic_fields.inc")
    shutil.copyfile("oracle/reference.rs", examples/"diagnostic_reference.rs")

def literal(s):
    return 'b"' + ''.join(f'\\x{c:02x}' for c in s.encode()) + '"'

def binary(data):
    return 'b"' + ''.join(f'\\x{c:02x}' for c in data) + '"'

def replay(rows):
    tests = []
    for i, row in enumerate(rows):
        name = row[0]
        body = f"pub fn test_at_{i}() -> bool:\n\tfacets fuel\n"
        if name == "class":
            _,tag,rank = row
            body += f"\treturn at_failure_class({tag})=={rank}\n"
        elif name == "decode":
            _,raw,ok,want=row
            body=f"pub fn test_at_decode_{i}() -> bool:\n\tfacets fuel\n"
            body+=f"\treturn at_diagnostics_decode_case(raw: {binary(raw)}, ok: {str(ok).lower()}, want: {literal(want)})\n"
        elif name == "io":
            _,kind,arg,expected = row
            n = len(expected.encode())
            size = len(arg.encode())+1
            body += f"""\tvar buf: FixedArray[u8,{size}]=fixed_new()
\tvar t: FixedArray[u32,{4*size}]=fixed_new()
\tvar seen: FixedArray[u32,{size+4}]=fixed_new()
\tvar dst: FixedArray[u8,{n}]=fixed_new()
\tlet count=at_diagnostics(mode: {kind}, s: {literal(arg)}, edit buf: buf.as_mut_slice(), edit t: t.as_mut_slice(), edit seen: seen.as_mut_slice(), edit dst: dst.as_mut_slice())
\treturn count=={n} and dst.as_slice().eq_at(0,{literal(expected)})
"""
        elif name == "lossy":
            _,raw,text = row
            n = len(text.encode())
            body += f"""\tvar d: FixedArray[u8,{max(1,n)}]=fixed_new()
\tlet n=at_lossy(raw: {binary(raw)}, edit d: d.as_mut_slice())
\treturn n=={n} and d.as_slice().eq_at(0,{literal(text)})
"""
        elif name == "cache":
            _,path,override,text = row
            n = len(text.encode())
            body += f"""\tvar d: FixedArray[u8,{max(1,n)}]=fixed_new()
\tlet n=at_swift_module_cache(dir: {literal(path)}, override_path: {literal(override or "")}, present: {str(override is not None).lower()}, edit d: d.as_mut_slice())
\treturn n=={n} and d.as_slice().eq_at(0,{literal(text)})
"""
        elif name == "artifact_path":
            _,root,path,expected=row
            n=len(expected.encode())
            body += f"""\tvar d: FixedArray[u8,{max(1,n)}]=fixed_new()
\tvar hash: FixedArray[u8,71]=fixed_new()
\tvar size: FixedArray[u64,1]=fixed_new()
\tlet n=at_artifact(root: {binary(root)}, path: {binary(path)}, data: b"", edit display: d.as_mut_slice().take_mut({n}), edit revision: hash.as_mut_slice(), edit size: size.as_mut_slice())
\treturn n=={n} and base_compare(a: d.as_slice().take(n), b: {literal(expected)})==0
"""
        elif name in ("artifact","artifact_repeat"):
            _,raw,expected = row
            if name=="artifact_repeat": raw=b"a"*raw
            assert len(raw)==expected["bytes"]
            path=expected["path"]
            body += f"""\tvar d: FixedArray[u8,{len(path)}]=fixed_new()
\tvar hash: FixedArray[u8,71]=fixed_new()\n\tvar size: FixedArray[u64,1]=fixed_new()
\tlet n=at_artifact(root: b"/tree", path: b"/tree/target/diagnostic-artifact", data: {literal("a"*len(raw)) if name=="artifact_repeat" else binary(raw)}, edit display: d.as_mut_slice(), edit revision: hash.as_mut_slice(), edit size: size.as_mut_slice())
\treturn size[0]=={expected["bytes"]} and n=={len(path)} and d.as_slice().eq_at(0,{literal(path)}) and hash.as_slice().eq_at(0,{literal(expected["revision"])})
"""
        else:
            body += typed_case(row,literal,binary)
        tests.append(body)
    return "\n".join(tests)

def optimized(name):
    shutil.copyfile(f"oracle/{name}.rs",tree/f"apple/tool/examples/diagnostic_{name}.rs")
    os.environ["DIAG_BINDINGS"] = str(work/"abi/diagnostics.rs")
    log = run(["cargo","rustc","--offline","--locked","-p","exact-apple-tool",
               "--example",f"diagnostic_{name}","--message-format=json","--","-C","opt-level=3",
               "-C","debug-assertions=no","-C","overflow-checks=no","-L",str(work),"-lstatic=diag"],tree)
    binary, = [v["executable"] for v in map(json.loads,log.splitlines()) if v.get("executable")]
    return binary

def main():
    if mode not in ([],["build"],["generated"],["bench"],["replay"],["integration"],["baseline"]):
        raise SystemExit("usage: ./check.sh [build|generated|bench|replay|integration|baseline]")
    if not mode:
        verify.published()
    compiler_hash=hashlib.sha256(Path(laser).read_bytes()).hexdigest()
    source = joined()
    (work/"diagnostics.lsrk").write_text(source)
    build = ["build","diagnostics.lsrk","--lean","--release","--static-lib","libdiag.a","--emit-abi","abi"]
    log = run([laser]+build, env=native)
    print(log[:550], flush=True)
    ok, total = (0,0) if "Lean CheckIr (no sites)" in log else map(int,re.search(r"(\d+)/(\d+) CheckIr sites approved by Lean",log).groups())
    if mode == ["build"]:
        return
    workspace()
    if mode in (["integration"],["baseline"]):
        import integration as extra
        if mode==["integration"]:
            extra.run()
        else:
            extra.reference()
        return
    command = ["cargo","run","--offline","--locked","-p","exact-apple-tool","--example","diagnostic_reference"]
    if mode in (["bench"],["generated"]):
        name = mode[0]
        binary = optimized(name)
        if name=="generated":
            print(run([binary],tree))
            return
        proc = subprocess.Popen([binary],stdout=subprocess.PIPE,text=True)
        output = proc.stdout.read()
        _, status, usage = os.wait4(proc.pid,0)
        proc.returncode = os.waitstatus_to_exitcode(status)
        assert proc.returncode == 0
        print(output,end="")
        print("peak RSS bytes",usage.ru_maxrss*(1 if sys.platform=="darwin" else 1024))
        return
    ref_env = os.environ.copy()
    ref_env.pop("EXACT_HOURLY_SWIFT_CACHE",None)
    raw = run(command,tree,ref_env)
    path = Path("oracle/vectors.jsonl")
    if path.read_text() != raw:
        raise ValueError("Rust oracle changed")
    rows = [json.loads(line) for line in raw.splitlines()]
    shutil.copyfile("oracle/qualification_control.rs",tree/"apple/tool/examples/qualification_control.rs")
    control_cmd=command[:-1]+["qualification_control"]
    decoded=run(control_cmd,tree,ref_env)
    if decoded!=Path("oracle/decode.jsonl").read_text():
        raise ValueError("Qualification references changed")
    decoder=list(map(json.loads,decoded.splitlines()))
    tests = replay(rows)+"\n"+Path("oracle/misuse.lsrk").read_text()+probes()
    tests+="\n"+replay(decoder)+"\n"+Path("oracle/decode_tests.lsrk").read_text()
    import wire
    import label_cases
    if label_cases.harvest(tree,run)!=Path("oracle/labels.jsonl").read_text():
        raise ValueError("Label inputs or rulings changed")
    if wire.harvest(tree,run,decoder)!=Path("oracle/loans.jsonl").read_text():
        raise ValueError("Typed record projections changed")
    tests+="\n"+wire.cases(rows,literal)
    (work/"assertions.txt").write_text(tests)
    (work/"tests.lsrk").write_text(source+"\n"+tests)
    result = run([laser,"test","tests.lsrk"],env=native)
    print(result[-350:])
    passed, count = map(int,re.search(r"(\d+)/(\d+) passed",result).groups())
    assert passed == count == tests.count("pub fn test_") and "3-arm parity" in result
    if mode == ["replay"]:
        return
    from adapter import overlay, bypass, commands, labels
    unicode_cmd = ["rustc","--edition","2021","-O","oracle/unicode.rs","-o",str(work/"unicode")]
    run(unicode_cmd,Path.cwd())
    assert run([str(work/"unicode")])==Path("unicode.lsrk").read_text()
    generated = json.loads(run([optimized("generated")],tree))
    assert all(generated[key]>=1000000 for key in ("artifact_path","root","cache","wire","decoder","app","command","lossy","compile_display","compile_debug","dispatch","terminal"))
    print(generated,flush=True)
    portable = verify.wasm(source,tests,count,run,native)
    ratchet = "ratchets::tests::a_proxy_far_above_earlier_readings_passes_and_remains_in_the_result"
    control = overlay.test("exact-apple-tool",["--lib","--","--exact",ratchet],"control.log")
    original=commands.capture()
    integration = overlay.integrate()
    streams=commands.compare(original)
    for name, result in [("control",control),("fulltool",integration[-1])]:
        output=(work/(name+".log")).read_text()
        refusal=re.search(r"Swift has [0-9]+ lines, ceiling [0-9]+; reduce its source",output)
        if refusal:
            result["refusal"]=refusal[0]
    labels_result=labels.check()
    label_replay=label_cases.replay(work,native,run)
    probe=bypass.check()
    print("Adapter early returns refused",len(probe["refused"]),flush=True)
    import original as controls
    seeds = controls.run()
    import codec_controls
    codec=codec_controls.check(source,replay(decoder)+"\n"+Path("oracle/decode_tests.lsrk").read_text()+"\n"+wire.typed(literal),work,native)
    survey = verify.survey()
    skips=["Windows build host enforcement (cfg windows)","ignored simulator qualification (requires a live simulator)"]
    if sys.platform!="darwin":
        skips.extend(["tool_children_inherit_a_raised_open_file_limit","a_carrier_build_starts_under_a_raised_open_file_limit"])
    if compiler_hash!=hashlib.sha256(Path(laser).read_bytes()).hexdigest():
        raise RuntimeError("Laser changed during the check. Rerun under one pin.")
    evidence = dict(skipped=skips,compiler_sha256=compiler_hash,
                    archive_sha256=hashlib.sha256((work/"libdiag.a").read_bytes()).hexdigest(),
                    bindings_sha256=hashlib.sha256((work/"abi/diagnostics.rs").read_bytes()).hexdigest(),
                    compiler=os.environ["K_PIN"],exact3=os.environ["EXACT3_PIN"],
                    host=platform.platform(),rustc=run(["rustc","--version"]).strip(),
                    rung1=dict(command="laser "+" ".join(build),approved=ok,residual=total-ok),
                    rung2=dict(reference=" ".join(command),command="laser test tests.lsrk",
                               vectors=len(rows)+len(decoder)+4,passed=passed,
                               records="cargo run --offline --locked -p exact-apple-tool --example diagnostic_loans",
                               labels=label_replay,codec_mutations=codec,arms=["optimized","sanitizer","Pilot"],
                               unicode="rustc --edition 2021 -O oracle/unicode.rs and byte comparison",
                               generated=dict(command="./check.sh generated",matched=generated),
                               wasm=portable,mutations=seeds,
                               kmutate=dict(command="python3 -B oracle/mutate.py",seed=1,refused=survey)),
                    decoder_control=dict(command=" ".join(control_cmd),vectors=len(decoder),refused=sum(not r[2] for r in decoder)),
                    rung3=dict(claimed=False,reference_control=control,streams=streams,tests=integration,labels=labels_result,probe=probe,
                               signal="Checked TERM arguments then used signal zero for refusal tests"))
    Path("evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
    if any(t["status"] or not t.get("suites") for t in [control,*integration]):
        raise SystemExit("Integration checks failed. See evidence.json and scratch logs.")

if __name__=="__main__":
    main()
