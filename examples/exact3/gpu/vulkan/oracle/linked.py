"""Re-run the typed group oracles against one uninstrumented production archive."""
import csv, hashlib, json, os, platform, re, runpy, shutil, subprocess
from pathlib import Path

root=Path.cwd()
target=Path(os.environ["CARGO_TARGET_DIR"]).resolve()
scratch=target/"vulkan_linked"
archive=target/"vulkan_join"
rust=Path(os.environ["RUST_TREE"]).resolve()
scratch.mkdir(exist_ok=True)
commands=[]

def run(args,label,extra=None,cwd=root):
    env={**os.environ,"TMPDIR":str(scratch),**(extra or {})}
    for name in ("GV_BYPASS","GV_FATAL_DIFF"):env.pop(name,None)
    cmd=" ".join(map(str,args)).replace(str(target),"$CARGO_TARGET_DIR")
    print("archive",label,flush=True)
    p=subprocess.run(args,cwd=cwd,env=env,text=True,capture_output=True)
    (scratch/(label+".log")).write_text(p.stdout+"\n"+p.stderr)
    commands.append(dict(command=cmd,exit=p.returncode))
    if p.returncode:
        print((p.stdout+"\n"+p.stderr)[-2000:])
        raise SystemExit(p.returncode)
    return p.stdout

def test(name,bridge):
    directory=root/name
    ws=scratch/"gpu"
    if ws.exists():shutil.rmtree(ws)
    shutil.copytree(rust/"gpu",ws,ignore=shutil.ignore_patterns(".git","target"))
    crate=ws/"vulkan"
    os.chdir(directory)
    try:
        script="oracle/expanded.py" if name=="access" else "oracle/stage.py"
        stage=runpy.run_path(script,init_globals={"Path":Path})["stage"]
        main=stage(crate)
    finally:
        os.chdir(root)
    unit="gv_linked_"+name
    (crate/"tests"/(unit+".rs")).write_text(Path("oracle/compare.in").read_text()+main)
    log=run(["cargo","rustc","--offline","--locked","--release","--manifest-path",ws/"Cargo.toml",
             "-p","exact-gpu-vulkan","--test",unit,"--message-format=json","--","--extern",f"bridge={bridge}"],name+"-build")
    binary=next(a["executable"] for a in map(json.loads,log.splitlines()) if a.get("executable") and a["target"]["name"]==unit)
    calls=scratch/(name+".calls")
    capture=scratch/(name+".vectors")
    for p in (calls,capture):p.unlink(missing_ok=True)
    log=run([binary,"--test-threads=1"],name,{"GV_CAPTURE":str(capture),"GV_CALLED":str(calls)})
    cases=calls.read_text().splitlines()
    vectors=capture.read_bytes().splitlines(True)
    evidence=json.loads((directory/"evidence.json").read_text())
    assert sorted(set(cases))==evidence["expanded" if name=="access" else "native"]["cases"] and len(cases)==len(vectors)
    if name=="readings":
        vectors=[v for c,v in zip(cases,vectors) if c.startswith("private::")]
    if name in ("processor","present"):vectors=list(dict.fromkeys(vectors))
    path={"access":"expanded-vectors","admission":"expanded"}.get(name,"vectors")
    assert b"".join(vectors)==(directory/"oracle"/path).read_bytes()
    passed=int(re.search(r"test result: ok\. (\d+) passed",log)[1])
    return dict(tests_reaching_k=len(set(cases)),rust_controls=passed-len(set(cases)),
                native_calls=len(cases),replayed_rows=len(vectors))

def extended_archive(source):
    # These writers use the same one-slice ABI. Run their fixed Rust
    # answers on the actual production graph, independently of any local
    # graph a group's standalone checker constructs.
    # Six object fixtures replace their production exports with test
    # drivers. Their trace rows belong to the per-unit replay only.
    object_units = Path("objects/join.txt").read_text().splitlines()[1:]
    files = {"commands": ["extended-vectors"], "windows": ["extended.vectors"],
             "objects": [Path(name).stem+".vectors" for name in object_units
                         if not (Path("objects/oracle")/(Path(name).stem+"_driver.lsrk")).exists()]}
    exports = set(re.findall(r"@export_abi\npub fn (gv_\w+)", source))
    calls = set()
    counts = {}
    rows = scratch/"expanded.rows"
    with rows.open("w") as f:
        for group, paths in files.items():
            counts[group] = 0
            for name in paths:
                vectors = (root/group/"oracle"/name).read_text().splitlines()
                assert vectors, name
                for row in vectors:
                    entry, before, after, status = json.loads(row)
                    assert entry in exports and len(before) == len(after), (group, entry)
                    calls.add(entry)
                    print(entry, status, len(before), *before, *after, file=f)
                counts[group] += len(vectors)
    match = scratch/"expanded.rs"
    match.write_text("match name {\n" + "".join(
        f'    "{name}" => k::{name}(&mut q),\n' for name in sorted(calls)) + "    _=>panic!()\n}\n")
    exe = scratch/"expanded-native"
    run(["rustc", "--edition=2024", "-O", "commands/oracle/linked.rs",
         "-L", f"native={archive}", "-lstatic=vulkan", "-o", exe], "expanded-build",
        {"GV_INTERFACE": str(archive/"abi/vulkan.rs"), "GV_CALLS": str(match)})
    for target, args in [("native64", [exe]), ("wasm32", ["node", "commands/oracle/linked.cjs",
                                                         archive/"vulkan.wasm"])]:
        assert int(run([*args, rows], "expanded-"+target)) == sum(counts.values())
    return dict(rows_per_target=counts, entries=sorted(calls),
                rows_sha256=hashlib.sha256(rows.read_bytes()).hexdigest())


def main():
    source=(archive/"vulkan.lsrk").read_text()
    assert (archive/"libvulkan.a").stat().st_size>0
    bridge=scratch/"libbridge.rlib"
    run(["rustc","--edition=2024","--crate-type=rlib","--crate-name","bridge",archive/"abi/vulkan.rs",
         "-L",f"native={archive}","-lstatic=vulkan","-o",bridge],"bridge")
    data=dict(compiler=os.environ["K_PIN"],exact3=os.environ["EXACT3_PIN"],
              host=platform.system()+" "+platform.machine(),rustc=run(["rustc","--version"],"rustc").strip(),
              source_sha256=hashlib.sha256(source.encode()).hexdigest(),groups={})
    runner=scratch/"adapter-replay"
    run(["rustc","--edition=2024","oracle/adapter_replay.rs","--extern",
         f"bridge={bridge}","-o",runner],"adapter-replay-build")
    counts=run([runner],"adapter-replay").splitlines()
    observed={name:int(count) for name,count in (line.split() for line in counts)}
    expected={}
    for path in Path("adapter/oracle").glob("*-vectors"):
        name=path.name.removesuffix("-vectors")
        rows=path.read_bytes().splitlines()
        expected[name]=len(rows) if name=="native" else sum(row.startswith(b"step ") for row in rows)
    assert len(counts)==len(expected) and observed==expected
    data["adapter_replay"]=observed
    data["expanded_replay"]=extended_archive(source)
    with open("GROUPS.tsv") as f:
        for row in csv.DictReader(f,delimiter="\t"):
            group=row["group"]
            if (Path(group)/"oracle/stage.py").is_file():
                assert (Path(group)/(group+".lsrk")).read_text() in source
                data["groups"][group]=test(group,bridge)
    data["commands"]=commands
    print(json.dumps(data["groups"]),flush=True)
    Path("linked-evidence.json").write_text(json.dumps(data,indent=2)+"\n")

if __name__=="__main__": main()
