"""Run from paint/. All intermediate files including mutated sources go in scratch."""
import hashlib, json, os, platform, re, shlex, shutil, subprocess, sys, tempfile
from pathlib import Path

root = Path.cwd()
target = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
target.mkdir(parents=True, exist_ok=True)
work = Path(tempfile.mkdtemp(prefix="cp_paint_", dir=target))
os.environ["TMPDIR"] = str(work)
laser = os.environ["LASER"]
files = ["../types","vendor/base/004/text","paint_field","shadows","motion"]
mode = sys.argv[1] if len(sys.argv)>1 else "all"
vectors = (root/"oracle/vectors.tsv").read_text()
pin = Path(os.getenv("KPORT","."))/"compiler-pin"
report = dict(host=platform.platform(), rust_pin=os.getenv("EXACT3_PIN"),
              laser_pin=pin.read_text().strip() if pin.exists() else os.environ["LASER_PIN"],
              laser_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),
              rustc=subprocess.check_output(["rustc","--version"],text=True).strip(),
              rungs={"1":[],"2":[],"3":[]})
rust = Path(os.environ.get("RUST_TREE",".")).resolve()

def run(rung,*cmd,cwd=work,refuse=False,**info):
    args=list(map(str,cmd))
    r=subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    label=shlex.join(args).replace(os.environ["CARGO_TARGET_DIR"],str(target))
    for path,name in [(work,"BUILD"),(root,"PAINT"),(laser,"LASER"),(target,"CARGO_TARGET_DIR"),(rust,"RUST_TREE")]:
        label=label.replace(str(path),"$"+name)
    rec=dict(command=label,exit=r.returncode,**info)
    report["rungs"][str(rung)].append(rec)
    lean=re.search(r'(\d+)/(\d+) sites Lean-certified',r.stdout)
    if lean:
        rec.update(approved=int(lean[1]),residual=int(lean[2])-int(lean[1]))
    tests=re.search(r'(\d+)/(\d+) passed',r.stdout)
    if tests:
        rec.update(passed=int(tests[1]),tests=int(tests[2]))
    if refuse:
        rec["refused"]=bool(r.returncode and tests and int(tests[1])<int(tests[2]))
    if (not refuse and r.returncode) or (refuse and not rec["refused"]):
        print(r.stdout[-2000:])
        raise RuntimeError(label)
    print(label[:90],r.returncode,flush=True)
    return r.stdout

def harness(record=False):
    log=run(2,"cargo","build","--offline","--locked","--release","-p","exact-core-plan","--message-format=json",cwd=rust)
    paths=[Path(f) for line in log.splitlines() if line.startswith("{")
           for f in json.loads(line).get("filenames",[]) if f.endswith((".rlib",".so",".dylib"))]
    crate,=[f for f in paths if f.name.startswith("libexact_core_plan")]
    flags=["-Cpanic=abort","--extern",f"exact_core_plan={crate}",
           *sorted({f"-Ldependency={f.parent}" for f in paths})]
    if mode=="bench":
        return bench(flags)
    run(2,"rustc","--edition=2021","-O",*flags,root/"oracle/main.rs","-o","harvest")
    data=run(2,"./harvest")
    if record:
        Path("oracle/vectors.tsv").write_text(data)
    elif data!=vectors:
        raise ValueError("the pinned vectors changed")

def bench(flags):
    os.environ["PAINT_ABI"]=str(work/"abi")
    run(2,"rustc","--edition=2021","-O","-Adead_code",*flags,root/"oracle/bench.rs",
        "-L","abi","-lstatic=cppaint","-o","bench")
    samples=[]
    for i in range(10):
        pair={}
        for arm in (["rust","k"] if i%2==0 else ["k","rust"]):
            ns,checksum=map(int,run(2,"time","-o","rss","-f","%M","./bench",arm).split())
            pair[arm]=dict(ns=ns,peak_kib=int((work/"rss").read_text()),checksum=checksum)
        assert pair["k"]["checksum"]==pair["rust"]["checksum"]
        if i:
            samples.append(pair)
            print(pair)
    baseline=dict(workload="field lookup",repetitions=5000,host=report["host"],pairs=samples)
    Path("baseline.json").write_text(json.dumps(baseline,indent=2)+"\n")

def suite():
    lines=[]
    for row in vectors.splitlines():
        kind,*a=row.split("\t")
        if kind=="press":
            bits,alpha,scale=a
            lines.append(f'cp_press_opacity_active({bits})=={alpha} and cp_press_scale_active({bits})=={scale}')
        elif kind in ("shadow","anim"):
            data,other,equal,count,is_exit=a
            left,right=["".join(f"\\x{b:02x}" for b in bytes.fromhex(h)) for h in (data,other)]
            anim=str(kind=="anim").lower()
            lines.append(f'cp_paint_check_list(data: b"{left}", other: b"{right}", equal: {equal}, count: {count}, exit: {is_exit}, anim: {anim})')
        elif kind=="field":
            name,code,ok=a
            text="".join(f"\\x{b:02x}" for b in name.encode())
            lines.append(f'cp_field(b"{text}")=={code}')
            if code!="4294967295":
                lines.append(f'cp_paint_field_supports_open_scalar({int(code)&255})=={ok}')
        else:
            raise ValueError(row)
    body=Path("oracle/lists.lsrk").read_text()
    for i in range(0,len(lines),20):
        body+=f"\n@export_abi\npub fn test_cp_paint_{i}() -> bool:\n\tfacets no_gc, fuel\n"
        body+="".join("\tif not ("+s+"): return false\n" for s in lines[i:i+20])
        body+="\treturn true\n"
    return body

edits={"opacity":("one-f32_from_bits(bits)>eps","one-f32_from_bits(bits)<eps"),
       "scale":("diff< -eps","diff> -eps"),
       "shadow":("inputs[1]=id","inputs[0]=id"),
       "stop":("mask>63","mask>=63"),
       "exit":("if exit: slot=4","if exit: slot=2"),
       "alias":('b"layout_transition"','b"Layout_transition"'),
       "open":("tag<=16","tag<16"), "side":("31|(1<<8)","31|(0<<8)")}

def check():
    source="\n".join(Path(os.getenv("PAINT_TYPES","../types.lsrk") if f=="../types" else f+".lsrk").read_text() for f in files)
    tests=suite()
    (work/"paint.lsrk").write_text(source)
    (work/"replay.lsrk").write_text(source+tests)
    if mode=="replay":
        run(2,laser,"test","replay.lsrk")
        return
    run(1,laser,"verify","paint.lsrk","--lean")
    run(1,laser,"build","paint.lsrk","--release","--lean","--emit-abi","abi","--static-lib","abi/libcppaint.a")
    harness()
    if mode=="bench": return
    run(2,laser,"test","replay.lsrk",vectors=len(vectors.splitlines()))
    run(1,laser,"build","replay.lsrk","--release","--lean","--target=wasm32","-o","replay.wasm")
    names=re.findall(r'pub fn (test_cp_\w+)',tests)
    run(2,"node",root/"oracle/wasm.js","replay.wasm",*names,count=len(names))
    for seed,(before,after) in edits.items():
        assert source.count(before)==1, seed
        (work/"fault.lsrk").write_text(source.replace(before,after)+tests)
        run(2,laser,"test","fault.lsrk",refuse=True,seed=seed)

if __name__=="__main__":
 try:
    check()
 except Exception as error:
    print("Logs in",work)
    report["failure"]=str(error)
    raise
 else:
    shutil.rmtree(work)
 finally:
    if mode not in ("bench","replay"):
        Path("evidence.json").write_text(json.dumps(report,indent=2)+"\n")
