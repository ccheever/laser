"""Darwin arm64, Python 3. Run with assertions. See README.md."""
import csv
import json
import os
from pathlib import Path
import re
import subprocess
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0,str(HERE.parent/"pyramid"))
from measure import run, digest
import measure as m
import linked
import results

PINS = {
    "libavcodec/aarch64/audiodsp_neon.S":"b0ff1cb86aeedf2a326e0aa954edb6c6884aaa0717046b1c4ab5c44d2c8e0ee8",
    "libavutil/aarch64/asm.S":"2891ff9920d10aa6760e611bd12a97983109f1b53664df6e5b2baf3f5c18a071",
    "libavcodec/audiodsp.h":"99e14dc0a627b595fc6e78fb7dcee2e6016807090c5806aabc2f157db0c6b053"
}
TOOLS = {
    "LASER":"f8c5f0d24912b4d0cdc3ef567d7eb55ca7ddd7571e2b725ed88857cbd1e3aeee",
    "LASER_LEAN_CHECK":"431d2ba27a0c69c9085947fa20b3d35c971327feeed2f5f3271779e2fc844159"
}


def archive(w,author,matched):
    folder=w/author
    folder.mkdir()
    src=folder/"history.lsrk"
    if author=="plain":
        source=(HERE/"willow/history.lsrk").read_text()
        i=source.index("  // The high index")
        j=source.index("  return 0",i)
        src.write_text(source[:i]+"  for i in 0..<history.len:\n    history[i]=0\n"+source[j:])
    else:
        src.write_bytes((HERE/author/src.name).read_bytes())
    laser=os.environ["LASER"]
    report=run(folder,laser,"verify",src.name,"--json","--explain")
    (folder/"verify.json").write_text(report)
    flags=["--symbol-prefix",author+"_","--emit-abi","native","--static-lib","native/lib.a"]
    # The independent authors used different system C compilers. Recover
    # their submitted archives first, then repeat with one common backend.
    env=os.environ.copy()
    if author=="reed" and not matched:
        env["PATH"]="/usr/bin:/bin:"+env["PATH"]
    status=subprocess.check_output([laser,"build",src.name,"--release","--json",*flags],
                                   cwd=folder,env=env,text=True)
    (folder/"build.json").write_text(status)
    verified=json.loads(report)
    assert verified["ok"] and json.loads(status)["ok"]
    print(author,digest(src),verified["lean_approved_sites"],verified["lean_total_sites"])
    return folder/"native/lib.a"


def controls(w,ffmpeg):
    # Assemble unmodified upstream sources with the required Darwin prefix.
    for name,expected in PINS.items():
        src=ffmpeg/name
        assert digest(src)==expected,name
        dest=w/name
        dest.parent.mkdir(parents=True,exist_ok=True)
        dest.write_bytes(src.read_bytes())
    (w/"config.h").write_text("#define EXTERN_ASM _\n#define CONFIG_PIC 1\n")
    run(w,"clang","-O3","-mcpu=native","-I.","-c","libavcodec/aarch64/audiodsp_neon.S","-o","clip.o")
    run(w,"rustc","--edition=2024","--crate-type=lib","--emit=obj","-Copt-level=3",
        "-Ctarget-cpu=native","-Cpanic=abort",HERE/"rust/history.rs","-o","rust.o")
    assert {s.split()[-1] for s in run(w,"llvm-nm","-gU","rust.o").splitlines()} == {
        "_"+a+"_"+op for a in ("tuned","natural") for op in ("clear","push","peek")}


def entry(name,op,names):
    if name=="repeat":
        return names[0]
    if name=="tiles":
        return "tiles" if op=="clear" else "tuned"
    if name=="stores":
        return "local" if op=="clear" else "tuned"
    if name=="local" and op=="push":
        return "tuned"
    return name


def dispatch(w,exe,positions,names):
    # Check both read-only arrays (oracle and timer). On this linker,
    # __TEXT maps from file offset zero and contains the string literals.
    symbols=run(w,"llvm-nm",exe)
    tables=re.findall(r"(?m)^([0-9a-f]+) s _arms$",symbols)
    assert len(tables)==2
    base,size,offset=linked.text_section(exe)
    data=exe.read_bytes()
    fixups=run(w,"xcrun","dyld_info","-fixups",exe)
    entries={int(p,16):int(v,16) for p,v in re.findall(
        r"__DATA_CONST\s+__const\s+(0x\w+)\s+rebase\s+(0x\w+)",fixups)}
    for address in tables:
        for i,name in enumerate(names):
            slot=int(address,16)+32*i
            label=offset+entries[slot]-base
            assert 0<=label<len(data) and data[label:].startswith(name.encode()+b"\0")
            for j,op in enumerate(("clear","push","peek"),1):
                symbol=entry(name,op,names)
                assert entries[slot+8*j]==positions["_"+symbol+"_"+op]
    return tables


def inspect(w,exe,positions,out):
    # Independent disassembly lengths and actual on-disk text must agree.
    text=run(w,"llvm-objdump","-d",exe)
    (w/(exe.name+".s")).write_text(text)
    clip="_ff_vector_clip_int32_neon"
    calls=re.findall(r"\bbl\s+(0x\w+)\s+<"+clip+">",text.split("<_expert_push>:\n")[1].split("\n\n")[0])
    assert list(map(lambda a:int(a,16),calls))==[positions[clip]]*2
    base,size,offset=linked.text_section(exe)
    addr=positions[clip]-base
    assert 0<=addr<=size-44
    # Compare all eleven instructions through RET to the original object.
    ob,sz,off=linked.text_section(w/"clip.o")
    assert ob==0 and sz>=44
    assert exe.read_bytes()[offset+addr:offset+addr+44]==(w/"clip.o").read_bytes()[off:off+44]
    linked.inspect(exe,positions,out=out)


def check_clears(w,exe):
    # Resolve the actual indirect symbol, not the nearest symbol printed
    # by the disassembler. The external arms are separate diagnostics.
    text=(w/(exe.name+".s")).read_text()
    symbols=run(w,"llvm-objdump","--macho","--indirect-symbols",exe)
    targets={int(a,16) for a in re.findall(r"(?m)^(0x\w+)\s+\d+\s+_bzero$",symbols)}
    assert targets
    for arm in ("tuned","natural","expert","loop","plain","reed","willow","local","marker"):
        body=text.split("<_"+arm+"_clear>:\n")[1].split("\n\n")[0]
        calls=[int(a,16) for a in re.findall(r"\bbl\s+(0x\w+)",body)]
        if arm in ("tuned","natural","expert","loop","plain"):
            assert len(calls)==1 and calls[0] in targets,arm
        else:
            assert not calls,arm


def build(w,ffmpeg,alt,replication,matched,zero,cross):
    w.mkdir()
    identity={k:digest(os.environ[k]) for k in TOOLS}
    if not replication and identity!=TOOLS:
        raise ValueError("Tool change, use --replication in a new directory")
    identity["replication"]=replication
    identity["matched_backend"]=matched
    if zero and not (alt and matched):
        raise ValueError("--zero needs --alternate --matched")
    if cross and (zero or not (alt and matched)):
        raise ValueError("--cross requires --alternate --matched without --zero")
    arms=results.arms(alt,zero,cross)
    subject=arms[0]
    driver=HERE
    if zero:
        # Sensitivity only. Reuse the original dispatch and duplicate slots.
        driver=w
        for f in ("oracle.c","time.c","control.c"):
            (driver/f).write_bytes((HERE/f).read_bytes())
        (driver/"api.h").write_text((HERE/"api.h").read_text().replace("reed","plain"))
    m.NAMES=["_"+a+"_"+op for a in arms[:-1] for op in ("clear","push","peek")
             if entry(a,op,arms)==a]
    m.NAMES.append("_ff_vector_clip_int32_neon")
    controls(w,ffmpeg)
    libraries=[archive(w,subject,matched)]
    if alt:
        libraries.append(archive(w,"willow",matched))
    flags=["clang","-O3","-mcpu=native","-std=c11","-Wall","-Wextra","-Werror","-I"+subject]
    if alt:
        flags.append("-DALTERNATE")
    if cross:
        flags.append("-DCROSS")
        libraries.extend(archive(w,s,True) for s in ("plain","marker"))
        run(w,"rustc","--edition=2024","--crate-type=lib","--emit=obj","-Copt-level=3",
            "-Ctarget-cpu=native","-Cpanic=abort",HERE/"rust/local.rs","-o","local.o")
        assert not run(w,"llvm-nm","-u","local.o").strip()
        identity["rust/local.rs"]=digest(HERE/"rust/local.rs")
        for s in ("plain","marker"):
            identity[s+"/history.lsrk"]=digest(w/s/"history.lsrk")
        for s in ("reed","willow","marker"):
            undef=run(w,"llvm-nm","-u",s+"/native/lib.a")
            assert not re.search(r"(?m)^\s*_\w",undef)
        assert "_bzero" in run(w,"llvm-nm","-u","plain/native/lib.a")
    for source,obj,extra in [("time","driver",[]),("oracle","oracle",[]),
                              ("control","loop",[]),("control","expert",["-DUSE_EXPERT"])]:
        run(w,*flags,*extra,"-c",driver/(source+".c"),"-o",obj+".o")
    m.LIBS=["oracle.o","expert.o","clip.o","rust.o",*(p.relative_to(w) for p in libraries)]
    if not alt or cross:
        m.LIBS.append("loop.o")
    if cross:
        m.LIBS.append("local.o")
    if not replication:
        reed="a402fcfe5e13519016b8ba364dd1c6645d286a6759c3760634fa008be5a584b7" if matched else (
            "c41e662ce12d31037a8eb835bfda9ec0451fde79af8c8810a2aad51c54c6298e")
        if not zero:
            assert digest(libraries[0])==reed
        if alt:
            assert digest(libraries[1])=="3cac3e14977aced229be5bc26c7873e103814ff24b26ed2e313f3cc38dfc3ce4"
    m.link(w)
    with (w/"positions.csv").open() as f, (w/"linked.csv").open("x") as out:
        print("exe,symbol,address,bytes,sha256",file=out)
        for row in csv.DictReader(f):
            exe=w/(row.pop("order")+row.pop("link"))
            positions={n:int(v,16) for n,v in row.items()}
            tables=dispatch(w,exe,positions,arms)
            print(exe.name,"dispatch",*tables)
            inspect(w,exe,positions,out)
            if cross:
                check_clears(w,exe)
            identity[exe.name]=digest(exe)
            log=run(w,exe)
            (w/(exe.name+".log")).write_text(log)
            print(exe.name,log.strip())
    for p in ["driver.o",*m.LIBS,"positions.csv","linked.csv"]:
        identity[str(p)]=digest(w/p)
    for p in ("oracle.c","api.h","control.c","time.c"):
        identity[p]=digest(driver/p)
    identity["rust/history.rs"]=digest(HERE/"rust/history.rs")
    identity[subject+"/history.lsrk"]=digest(w/subject/"history.lsrk")
    if alt:
        identity["willow/history.lsrk"]=digest(HERE/"willow/history.lsrk")
    (w/"objects.json").write_text(json.dumps(identity,indent=2)+"\n")


if __name__=="__main__":
    import argparse
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("work",type=Path)
    parser.add_argument("ffmpeg",type=Path)
    parser.add_argument("--matched",action="store_true")
    parser.add_argument("--alternate",action="store_true")
    parser.add_argument("--replication",action="store_true")
    parser.add_argument("--zero",action="store_true")
    parser.add_argument("--cross",action="store_true")
    args=parser.parse_args()
    if not __debug__:
        raise RuntimeError("Assertions required")
    build(args.work.resolve(),args.ffmpeg.resolve(),args.alternate,args.replication,args.matched,args.zero,args.cross)
