"""Build K without Rust inputs, then obtain answers from the pinned Rust tree."""
from collections import Counter
from functools import cache
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shlex
import shutil
import subprocess
import sys

from laser_tests import complete
from join import library, schema
from report import audit, compare, write
from partition import check

root = Path.cwd()
build = Path(os.environ["P3_BUILD"]).resolve()
game = Path(os.environ["RUST_TREE"]).resolve() / "game"
crate = game / "physics/3d"
laser = os.environ["LASER"]
evidence = dict(exact3=os.environ["EXACT3_PIN"], compiler=os.getenv("K_PIN") or os.environ["LASER_PIN"],
                rustc=subprocess.check_output(["rustc","--version"], text=True).strip(),
                host=platform.platform(), commands=[])

def group_bridge(cmd):
    # Geometry also compiles a combined projection outside group.py.
    # Use the actual closure being linked in either entry.
    binding=next(arg for arg in cmd if str(arg).startswith("abi/") and str(arg).endswith(".rs"))
    name=Path(binding).stem
    production=(build/(name+".lsrk")).read_text()
    if "record P3TreeSlot:" not in production: return cmd
    from resident import compile_owner
    evidence["resident"]=compile_owner(production,name)
    at=cmd.index("-lstatic=group")+1
    joined=tuple("bindings.rs" if arg==binding else arg for arg in cmd)
    return joined[:at]+("-lstatic=resident","-lstatic=families")+joined[at:]

def run(*cmd, cwd=build, reject=False, binary=False):
    if cmd[0]=="rustc" and "--crate-name=group_bridge" in cmd and "-lstatic=group" in cmd:
        cmd=group_bridge(cmd)
    # A loop-bound change can cycle without leaving the linear memory.
    # Propagate TimeoutExpired so a hung replay never counts as a refusal.
    limit = 120 if reject and cmd[0]=="node" and "mutant.wasm" in cmd else None
    result = subprocess.run(cmd, cwd=cwd, text=not binary, stdout=subprocess.PIPE,
                            stderr=subprocess.PIPE, timeout=limit)
    display = shlex.join(map(str,cmd))
    for path, var in [(laser,"$LASER"), (root,"$CRATE"), (build,"$BUILD"), (game,"$RUST_TREE/game")]:
        display = display.replace(str(path),var)
    display = display.replace(os.environ["CARGO_TARGET_DIR"],"$CARGO_TARGET_DIR")
    evidence["commands"].append(dict(command=display,exit=result.returncode))
    if bool(result.returncode) != reject:
        print(display, result.stdout[-2400:], result.stderr[-2400:], flush=True)
        raise RuntimeError("unexpected exit status")
    return result.stdout

def wasm_linker():
    # Some Linux installations have clang but no matching versioned linker.
    trace = subprocess.run(["clang","-###","--target=wasm32","-nostdlib","-x","c","-"],
                           cwd=build, text=True, capture_output=True).stderr
    want = re.search(r'"(wasm-ld(?:-\d+)?)"', trace)
    if want and not shutil.which(want[1]):
        triple = re.search(r"host: (.+)",run("rustc","-vV"))[1]
        lld = Path(run("rustc","--print","sysroot").strip()) / "lib/rustlib" / triple / "bin/rust-lld"
        link = build / want[1]
        if link.is_symlink():
            link.unlink()
        link.symlink_to(lld)
        os.environ["PATH"] = str(build) + os.pathsep + os.environ["PATH"]

def rust(for_cases=False):
    # All observers in this invocation read the same pinned workspace.
    # Keep adapter --extern arguments local to each invocation of rustc.
    return list(rust_command(for_cases))

@cache
def rust_command(for_cases):
    names = ["exact-game-physics-3d","exact-game-math","exact-game-physics-core"]
    args = [a for n in names for a in ("-p",n)]
    output = run("cargo","build","--offline","--locked","--release","--message-format=json",*args,cwd=game)
    libs = {}
    for line in output.splitlines():
        item=json.loads(line)
        if item["reason"] == "compiler-artifact":
            for f in item["filenames"]:
                if f.endswith((".rlib",".so",".dylib")):
                    libs[item["target"]["name"]] = Path(f)
    cmd = ["rustc","--edition=2021","-O","-Coverflow-checks=yes"]
    for path in sorted(set(p.parent for p in libs.values())):
        cmd += ["-L","dependency="+str(path)]
    if for_cases:
        names = [*names[1:],"exact-game-core","exact-game-collide","exact-game-data",
                 "exact-game-spatial","exact-game-physics-sources"]
    for name in names:
        dep = name.replace("-","_")
        cmd += ["--extern",f"{dep}={libs[dep]}"]
    return tuple(cmd)

def harvest(cmd):
    shutil.copyfile(crate/"tests/unit/spatial_math.rs",build/"spatial_math_cases.rs")
    shutil.copyfile("oracle/vectors.rs",build/"vectors.rs")
    run(*cmd,"--test","vectors.rs","-o","vectors")
    log = run("./vectors","--test-threads=1","--nocapture")
    evidence["harvest_tests"]=int(re.search(r"test result: ok. (\d+) passed",log)[1])
    rows = re.findall(r"P3 (\w+(?: [0-9a-f]{8})+)", log)
    shutil.copyfile(crate/"src/tumble.rs",build/"stock_tumble.rs")
    shutil.copyfile("oracle/turn.rs",build/"turn.rs")
    run(*cmd,"turn.rs","-o","turn")
    rows.extend(line.removeprefix("P3 ") for line in run("./turn").splitlines())
    assert rows
    return rows

def suite(body,rows):
    cases=["test_p3_private"]
    code = [body, Path("oracle/replay.lsrk").read_text()]
    code.append("pub fn test_p3_private() -> bool:\n\treturn p3_internal_checks()")
    for op in sorted({r.split()[0] for r in rows}):
        data = [r.split()[1:] for r in rows if r.split()[0]==op]
        for start in range(0,len(data),16):
            name = f"test_p3_{op}_{start}"
            cases.append(name)
            code.append(f"pub fn {name}() -> bool:\n\tfacets fuel")
            block=data[start:start+16]
            size=len(block[0])*4
            assert all(len(row)*4==size for row in block)
            v=b"".join(int(w,16).to_bytes(4,"little") for row in block for w in row)
            text="".join(f"\\x{x:02x}" for x in v)
            code.append(f'\tlet data=b"{text}"')
            code.append(f"\tfor i in 0..<{len(block)}:")
            code.append(f"\t\tlet rest=data.tail(i*{size})")
            code.append(f"\t\tif not p3_replay_{op}(rest.take({size})): return false")
            code.append("\treturn true")
    code.append("@export_abi\npub fn p3_replay() -> u32:\n\tfacets fuel")
    for i,name in enumerate(cases):
        code.append(f"\tif not {name}(): return {i+1}")
    code.append("\treturn 0")
    return "\n".join(code)+"\n", len(cases)

def parity(body,rows,mutation=False):
    code,n = suite(body,rows)
    source="mutant.lsrk" if mutation else "suite.lsrk"
    (build/source).write_text(code)
    result=complete(json.loads(run(laser,"test",source,"--native-timeout-ms","3600000","--json",reject=mutation)),source,mutation)
    if mutation:
        assert result["failed"]>0
    else:
        assert result["passed"]==n and not result["failed"]
    return result

def main():
    if sys.argv[1:]==["mutations"]:
        print(audit(build))
        return
    body=library()
    test_body=library(Path("oracle/replay.lsrk").read_text())
    if sys.argv[1:]==["audit"]:
        wasm_linker()
        recorded=Path("oracle/vectors.txt")
        ops=sorted({x.split()[0] for x in recorded.read_text().splitlines()})
        code=test_body+Path("oracle/replay.lsrk").read_text()
        code+="\n@export_abi\npub fn p3_audit(op: u32, v: Slice[u8]) -> u32:\n\tfacets fuel\n"
        code+=f"\tif op=={len(ops)} and p3_internal_checks(): return 0\n"
        for i,op in enumerate(ops):
            code+=f"\tif op=={i} and p3_replay_{op}(v): return 0\n"
        (build/"audit.lsrk").write_text(code+"\treturn 1\n")
        run(laser,"build","audit.lsrk","--target=wasm32","--dev","--lean","-o","audit.wasm")
        print(run("node",root/"oracle/audit.mjs",recorded.resolve()))
        return
    if sys.argv[1:]==["replay"]:
        parity(test_body,Path("oracle/vectors.txt").read_text().splitlines())
        return
    (build/"p3.lsrk").write_text(body)
    evidence["sha256"]=hashlib.sha256(body.encode()).hexdigest()
    for arch in ("native64","wasm32"):
        proof=json.loads(run(laser,"verify","p3.lsrk","--lean","--target="+arch,"--json"))
        assert proof["ok"] and proof["lean_certify_ok"]
        n=proof["lean_approved_sites"]
        evidence[arch]=dict(approved=n,residual=proof["lean_total_sites"]-n)
    run(laser,"build","p3.lsrk","--release","--lean","--emit-abi","abi")
    wasm_linker()
    cmd=rust()
    run("clang","-std=c11","-O3","-ffp-contract=off","-c","abi/p3.c","-o","p3.o")
    run("ar","rcs","libp3.a","p3.o")
    run("rustc","--edition=2021","--crate-type=rlib","--crate-name=p3_bridge","abi/p3.rs",
        "-L.","-lstatic=p3","-o","libp3_bridge.rlib")
    evidence["bridge_files"]={p:hashlib.sha256((build/p).read_bytes()).hexdigest()
                              for p in ("p3.o","abi/p3.rs","abi/p3.h")}
    if sys.argv[1:]==["bench"]:
        from bench import bench
        bench(build,cmd,run,evidence)
        return
    assert sys.argv[1:] in ([],["differential"])
    evidence["assignment"]=check(game)
    (build/"fields.lsrk").write_text(schema())
    shutil.copyfile("oracle/headers.lsrk",build/"headers.lsrk")
    evidence["header_tests"]=complete(json.loads(run(laser,"test","headers.lsrk","--native-timeout-ms","3600000","--json")),"headers.lsrk")["passed"]
    assert evidence["header_tests"]==1
    rows=harvest(cmd)
    from capture import capture
    rows.extend(capture(crate,build,rust(True),run,evidence))
    recorded=Path("oracle/vectors.txt")
    assert rows==recorded.read_text().splitlines()
    evidence["vectors_sha256"]=hashlib.sha256(recorded.read_bytes()).hexdigest()
    evidence["vectors"]=Counter(r.split()[0] for r in rows)
    print("Rust vectors",evidence["vectors"],flush=True)
    evidence["three_arm_tests"]=parity(test_body,rows)["passed"]
    evidence["private_tests"]=1
    run(laser,"build","suite.lsrk","--target=wasm32","--release","--lean","-o","suite.wasm")
    run("node",root/"oracle/wasm.mjs")
    evidence["wasm_vectors"]=len(rows)
    from forward import challenge
    evidence["adapter"]=challenge(build,cmd,run,rows)
    print("Adapter",evidence["adapter"]["vectors"],"vectors,",
          len(evidence["adapter"]["early_returns"]),"early returns refused", flush=True)
    evidence["rejected"]=[]
    for line in Path("oracle/mutations.tsv").read_text().splitlines():
        op,old,new=line.split("\t")
        subset=[r for r in rows if r.startswith(op+" ")]
        assert body.count(old)==1 and subset,old
        result=parity(test_body.replace(old,new),subset,True)
        evidence["rejected"].append(dict(op=op,before=old,after=new,failed=result["failed"]))
    print("Rejected",len(evidence["rejected"]),"mutations", flush=True)
    write(evidence)
    if sys.argv[1:]==["differential"]:
        return
    # Reuse the sweep only while the replay, vectors and every measured source match.
    receipt=json.loads(Path("rotation/sweep.json").read_bytes())
    for path,digest in receipt["inputs"].items():
        assert hashlib.sha256(Path(path).read_bytes()).hexdigest()==digest,path
    for item in receipt["kmutate"]:
        path=Path(item["command"][1])
        assert hashlib.sha256(path.read_bytes()).hexdigest()==item["source_sha256"],path
    evidence["kmutate"]=receipt["kmutate"]
    evidence["sweep_compiler"]=receipt["compiler"]
    write(evidence)
    from integration import run_suite
    stock=run_suite(game,build,False)
    from report import diagnose_saves
    if stock["3d"]["failures"]:
        evidence["save_diagnostics"]=diagnose_saves(stock,build,root,rust(True),run)
    adapted=run_suite(game,build,True)
    if not compare(evidence,stock,adapted):
        raise SystemExit(1)
if __name__=="__main__":
    main()
