"""LLP 0049.017.014. Use private archives of the published O4/O5 fixtures."""
import json
import os
from pathlib import Path
import re
import struct
import subprocess as sp
import sys
import time

HERE = Path(__file__).resolve().parent
ROOT = Path(sys.argv[1]).resolve()
WORK = ROOT/"vm"
O4 = ROOT/"src/examples/o4"
O5 = ROOT/"src/o5"
SRC = WORK/"crates/ibex-vm/src"
OUT = ROOT/"results"
PROVIDERS = ("k", "matched", "mixed", "expert", "tuned", "delegate")
ARMS = ("shipping", "repeat", *PROVIDERS)
if not __debug__:
    raise RuntimeError("Assertions are required")


def command(*args, **kw):
    return sp.check_output(args, cwd=WORK, text=True, **kw)


def materialize(repo, rev, files):
    payload = sp.check_output(["git","-C",repo,"archive",rev,*files])
    sp.run(["tar","xf","-","-C",ROOT/"src"],input=payload,check=True)


def save(file, data):
    file.write_text(json.dumps(data, sort_keys=True, indent=2)+"\n")


if __name__=="__main__" and sys.argv[2] in ("--init","--sources"):
    # ROOT must be an empty disposable directory.
    assert not list(ROOT.iterdir())
    WORK.mkdir()
    (ROOT/"src").mkdir()
    materialize(sys.argv[3],"c57fa88eb6d5818504f810547ad89e011b230f6b",
                ["examples/o4/"+x for x in ["next/mixed.S","integration/bridge.rs",
                 "next/isolated/results/build.json","controls"]])
    materialize(sys.argv[4],"b54fcdd3dd0b7cf04fd21fd015c912c6b1842e49",["o5/vm","o5/machine"])

sys.path.insert(0,str(O5/"vm"))
import run
from run import build
run.ARMS = ARMS
build.ARMS = PROVIDERS


def baseline():
    build.archive(Path(sys.argv[5]).resolve(),WORK)
    save(WORK/"shipping.json",build.compile_vm(WORK,"shipping"))
    (WORK/"original.rs").write_bytes((SRC/"json.rs").read_bytes())
    (WORK/"lib-original.rs").write_bytes((SRC/"lib.rs").read_bytes())
    compiler = Path(sys.argv[6]).resolve()
    result = sp.check_output([compiler,"build",HERE/"scan.lsrk","--release","--lean",
                              "--emit-abi",ROOT/"k","--static-lib",ROOT/"k/lib.a","--json"])
    (ROOT/"scan.json").write_bytes(result)


def bridge(arm):
    if arm in ("k","matched"):
        return (HERE/"bridge.rs").read_text(),"scan"
    if arm=="delegate":
        return (O5/"vm/adapter.rs").read_text(),"delegate"
    text = (O4/"integration/bridge.rs").read_text()
    text = text[:text.index("    fn o4_ascii")] + text[text.index("    fn o4_json"):]
    text = text[:text.index("#[inline]")] + text[text.index("#[inline]\npub fn scan"):]
    return text.replace("a: usize, b: usize, c: usize","a: *const u8, b: *const u8, c: *const u8").replace(
        "as_ptr(), 0, 0, 0,", "as_ptr(), null(), null(), null(),")+"\nuse core::ptr::null;\n","scan"


def assembly(code, obj, *flags):
    command("clang",*flags,"-c","-x","assembler","-","-o",obj,input=code)


def objects(arm, gap):
    pad = ".p2align 6\n"+" nop\n"*gap
    prefix = WORK/f"{arm}-{gap}.o"
    if arm in ("k","matched"):
        assembly(".text\n.p2align 6\n.globl _marker\n.no_dead_strip _marker\n_marker:\n"+
                 " nop\n"*(16+gap),prefix)
        if arm=="k":
            return [prefix,ROOT/"k/lib.a"]
        obj = WORK/"matched.o"
        command("rustc","--edition=2024","--crate-type=lib","--emit=obj","-O",
                "-Ctarget-cpu=native",HERE/"matched.rs","-o",obj)
        return [prefix,obj]
    if arm=="delegate":
        text = (O5/"machine/scan.S").read_text().replace(".p2align 4",pad)
    elif arm=="mixed":
        text = (O4/"next/mixed.S").read_text()
    elif arm=="expert":
        text = (O4/"controls/expert.S").read_text().split("_expert_json:\n")[1]
        text = ".text\n.globl _o4_json\n_o4_json:\n"+text.split(".p2align 5\n.globl _expert_xor")[0]
        text += "\n.globl _o4_json_end\n_o4_json_end:\n nop\n"
    else:
        command("rustc","--edition=2021","--crate-type=lib","-O","-Ctarget-cpu=native",
                "--emit=asm",O4/"controls/tuned.rs","-o","tuned.s")
        text = (WORK/"tuned.s").read_text().split(".cfi_endproc",1)[1].split(".globl\t_tuned_xor")[0]
        text = text.replace("_tuned_json","_o4_json")+"\n.globl _o4_json_end\n_o4_json_end:\n nop\n"
    if arm!="delegate":
        assert text.count("_o4_json:\n")==1
        text = text.replace("_o4_json:\n",pad+"_o4_json:\n")+"\n.no_dead_strip _o4_json_end\n"
    assembly(text,prefix,*(["-march=armv8.6-a+cssc"] if arm=="tuned" else []))
    return [prefix]


def installed(exe, arm, obj, placement):
    if arm=="delegate":
        return build.inspect(exe)
    nm = command("nm","-n",exe)
    def symbol(name):
        return int(re.search(r"^([0-9a-f]+) T _"+name+"$",nm,re.M)[1],16)
    k = arm in ("k","matched")
    addr = symbol("laser_scan" if k else "o4_json")
    fields = command("otool","-l",exe).split("sectname __text\n",1)[1].split("flags",1)[0]
    base,size,pos = [int(re.search(r"\b"+x+r"\s+(\w+)",fields)[1],0)
                     for x in ("addr","size","offset")]
    text = exe.read_bytes()[pos:pos+size]
    sites = []
    for i,(w,) in enumerate(struct.iter_unpack("<I",text)):
        if w >> 26 == 0b100101 and base+4*(i+((w&0x3ffffff)^0x2000000)-0x2000000)==addr:
            sites.append(hex(base+4*i))
    assert sites and base<=addr<base+size
    if k:
        words = re.findall(r"^\s*[0-9a-f]+:\s+([0-9a-f]{8})\s+",command("llvm-objdump","-d",obj),re.M)
        expected = b"".join(struct.pack("<I",int(x,16)) for x in words)
        assert expected and text[addr-base:addr-base+len(expected)]==expected
    else:
        end = symbol("o4_json_end")
        assert addr<end<=base+size
        expected = text[addr-base:end-base]
        if arm in ("mixed","expert"):
            old = json.loads((O4/"next/isolated/results/build.json").read_text())
            assert expected.hex()==old[arm+"_"+placement]["linked"]["json"]["bytes_hex"]
    return dict(address=hex(addr),bl=sites,hex=expected.hex())


def compile_arm(arm, placement):
    key = arm+"_"+placement
    exe = WORK/key
    code,method = bridge(arm)
    for name,text in [("common.rs",code),("lib.rs",(WORK/"lib-original.rs").read_text()+"\nmod common;\n"),
                      ("json.rs",(WORK/"original.rs").read_text().replace("scan_json_string_ascii(&",
                                                                        "crate::common::"+method+"(&"))]:
        f = SRC/name
        if not f.exists() or f.read_text()!=text:
            f.write_text(text)
    assert (SRC/"json.rs").read_text().count("crate::common::"+method+"(&")==2
    objs = objects(arm,0 if placement=="a" else 7)
    if exe.exists():
        raise FileExistsError(f"Use a new build directory. {exe} already exists")
    start = time.monotonic()
    command("cargo","rustc","--offline","--locked","--release","-p","ibex-vm","--bin",build.DRIVER,
            "--",*[f"-Clink-arg={p}" for p in objs],
            env=dict(os.environ,CARGO_PROFILE_RELEASE_STRIP="none",RUSTFLAGS="-Ctarget-cpu=native",
                     CARGO_TARGET_DIR=str(WORK/"target")))
    import shutil
    shutil.copy2(WORK/"target/release"/build.DRIVER,exe)
    save(WORK/(key+".json"),dict(seconds=time.monotonic()-start,sha256=build.digest(exe)))
    info = json.loads((WORK/(key+".json")).read_text())
    assert info["sha256"]==build.digest(exe)
    info.update(size=exe.stat().st_size,leaf=installed(exe,arm,objs[-1],placement))
    print(key,info["leaf"]["address"],len(info["leaf"]["hex"])//2,flush=True)
    return info


def prepare():
    OUT.mkdir(exist_ok=True)
    data = {"shipping":json.loads((WORK/"shipping.json").read_text())}
    assert data["shipping"]["sha256"]==build.digest(WORK/"shipping")
    for arm in PROVIDERS:
        a,b = [compile_arm(arm,p) for p in "ab"]
        assert a["leaf"]["address"] != b["leaf"]["address"],arm
        data[arm+"_a"],data[arm+"_b"] = a,b
    save(OUT/"build.json",data)


if __name__=="__main__":
    if sys.argv[2]=="--sources":
        pass
    elif sys.argv[2]=="--init":
        baseline()
    elif sys.argv[2]=="--build":
        prepare()
    else:
        raise ValueError(sys.argv[2])
