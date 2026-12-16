"""Keep the lead's historical clock campaign separate from new owners."""
import os, sys, json, re, shutil, subprocess, hashlib, csv
from pathlib import Path
sys.path.insert(0,str(Path("../oracle").resolve()))
import group as g
import fault_run as f

root=Path.cwd()
base=g.S
work=base/os.environ.get("CLOCK_WORK","extended")
work.mkdir(exist_ok=True)
src=g.rust/"gpu/vulkan/src"
names=Path("join.txt").read_text().splitlines()
units={p:Path(p).read_bytes() for p in names}
imports=[line for body in units.values() for line in body.splitlines(True) if line.startswith(b'from "')]
units={p:re.sub(rb'(?m)^from ".*\n',b'',body) for p,body in units.items()}
deps={name:((Path("..") if name=="shared.lsrk" else Path("../shared"))/name).read_bytes() for name in re.findall(r'from "(\w+.lsrk)"',b''.join(imports).decode())}
def merged(lines):
    modules={}
    for line in lines:
        file,names=line.strip().split(b" import ")
        modules.setdefault(file,set()).update(names.split(b", "))
    return b"".join(file+b" import "+b", ".join(sorted(names))+b"\n" for file,names in modules.items())
prefix=merged(imports)
if 'mode.lsrk' in units:
    deps["shared.lsrk"]=Path("../shared.lsrk").read_bytes()
    prefix+=Path("../core/timing.lsrk").read_bytes()+b'\n'
prefix+=units.pop('clock.lsrk')+b'\n'
for p,b in deps.items(): (work/p).write_bytes(b)
prefix+=Path("../workers/thread_join.lsrk").read_bytes()+b"\n"
body=prefix+b'\n'.join(units.values())
(work/'unit.lsrk').write_bytes(body)
g.S=work

def task_owner():
    parts=[deps["worker_control.lsrk"],units["worker.lsrk"],units["task.lsrk"]]
    source=re.sub(rb'(?m)^@export_abi\n',b'',b'\n'.join(parts))
    source=re.sub(rb'(?m)^pub fn ',b'fn ',source)
    (work/"gvtask.lsrk").write_bytes(source)
    out=g.run([g.laser,"build",work/"gvtask.lsrk","--owner","GvClockTask","--release","--lean","--emit-abi",work/"taskabi","--static-lib",work/"libgvtask.a"],"task-owner")
    return dict(sha256=f.digest(source),build=out.splitlines()[-1].replace(str(work),"$S"))

def owner():
    # The native owner ABI needs a single translation unit. Stage all
    # published declarations and functions verbatim with private linkage.
    names=["clock","sink","executor","recovery","session"]
    parts=[deps[k+".lsrk"] for k in ("update_source","display_update","device_fault","generation")]
    parts.extend(Path(n+".lsrk").read_bytes() for n in names)
    source=re.sub(rb'(?m)^(from ".*|@export_abi)\n',b'',b'\n'.join(parts))
    source=re.sub(rb'(?m)^pub fn ',b'fn ',source)
    (work/"gvclock.lsrk").write_bytes(source)
    out=g.run([g.laser,"build",work/"gvclock.lsrk","--owner","GvClockSession","--release","--lean","--emit-abi",work/"ownerabi","--static-lib",work/"libgvclock.a"],"owner")
    return dict(sha256=f.digest(source),build=out.splitlines()[-1].replace(str(work),"$S"))

def build():
    out=g.run([g.laser,"build",work/"unit.lsrk","--release","--lean","--emit-abi",work/"abi","--static-lib",work/"libextended.a"],"extended")
    ok,total=map(int,re.search(r"LEAN (\d+)/(\d+)",out).groups())
    return dict(task_owner=task_owner(),owner=owner(),approved=ok,total=total,residual=total-ok,sha256=f.digest(body),siblings=f.inputs(deps))

def capture():
    s=(src/"pacing.rs").read_text()
    code=Path("oracle/clock.in").read_text().splitlines()[0]+"\n"
    code+=s[s.index("const SECOND"):s.index("const POLL_INTERVAL")]
    code+="mod reference { use super::*;\n"+s[s.index("#[derive(Clone, Copy, Debug)]\npub struct DisplayUpdate"):s.index("/// A Vulkan update does not bind")]
    code+=Path("oracle/capture.in").read_text()+"}\nfn main(){reference::capture()}"
    (work/"capture.rs").write_text(code)
    g.run(["rustc","--edition=2024","--cfg","test","-O","-Adead_code",work/"capture.rs","-o",work/"capture"],"compile-capture")
    rows=g.run([work/"capture"],"capture")
    saved=Path("oracle/extended-vectors")
    if g.mode=="record": saved.write_text(rows)
    assert saved.read_text()==rows, "Rust answers changed"
    return rows

def replay(rows):
    folder=work/"oracle"
    folder.mkdir(exist_ok=True)
    (folder/"vectors").write_text(rows)
    (folder/"guards.lsrk").write_bytes(b"\n".join(p.read_bytes() for p in sorted(Path("oracle").glob("*-tests.lsrk"))))
    os.chdir(work)
    try:
        result=g.replay(set(json.loads(line)[0] for line in rows.splitlines()))
    finally: os.chdir(root)
    tests=f.test_exports((work/"tests").read_bytes())
    (work/"wasm.lsrk").write_bytes(body+b'\n'+tests)
    g.run([g.laser,"build",work/"wasm.lsrk","--target=wasm32","--release","--lean","-o",work/"wasm.wasm"],"wasm-build")
    result["wasm"]=int(g.run(["node","../oracle/wasm.cjs",work/"wasm.wasm"],"wasm"))
    assert result["wasm"]==result["tests"]
    return result

def main():
    data=dict(lean=build())
    if os.environ.get("HOST_ONLY"):
        from adapter import dependent
        print(dependent.run())
        return
    if os.environ.get("BUILD_ONLY"): return
    if os.environ.get("OVERLAY_ONLY"):
        from adapter import overlay
        result=overlay.run()
        print(result["stock"])
        return
    rows=capture()
    data["replay"]=replay(rows)
    data["vectors_sha256"]=f.digest(rows.encode())
    (work/"results.json").write_text(json.dumps(data,indent=2))
    print(data,flush=True)

if __name__=="__main__": main()
