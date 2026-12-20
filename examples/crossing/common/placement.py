"""Repeat the development comparison with a relocated shipping control."""
import json
import os
from pathlib import Path
import re
import shutil
import sys
import time
from compare import (HERE, SRC, WORK, OUT, ARMS, PROVIDERS, assembly, command,
                     build, run, save)
import results

ADDED = ("inline","register")
ALL = (*ARMS,*ADDED)
P = OUT/"placement"
REGISTER = """
unsafe extern "C" { fn scalar_register(ptr: *const u8, len: u32) -> u32; }

#[inline]
pub fn scan(bytes: &[u8]) -> (usize, bool) {
    if bytes.len() >= 1 << 31 {
        return crate::json::scan_json_string_ascii(bytes);
    }
    // Synchronous call, immutable slice, no escape.
    let word = unsafe { scalar_register(bytes.as_ptr(), bytes.len() as u32) };
    ((word & 0x7fff_ffff) as usize, word >> 31 == 1)
}
"""


def address(exe, name):
    nm = command("nm","-n",exe)
    line, = re.findall(r"^([0-9a-f]+) [tT] \S*"+name+"$",nm,re.M)
    return int(line,16)


def add(arm):
    original = (WORK/"original.rs").read_text()
    lib = (WORK/"lib-original.rs").read_text()
    extra = []
    if arm!="shipping":
        source = (HERE/"inline.rs").read_text() if arm=="inline" else REGISTER
        (SRC/"common.rs").write_text(source)
        lib += "\nmod common;\n"
        original = original.replace("scan_json_string_ascii(&","crate::common::scan(&")
        assert original.count("crate::common::scan(&")==2
        if arm=="register":
            obj = WORK/"register.o"
            command("rustc","--edition=2024","--crate-type=lib","--emit=obj","-O",
                    "-Ctarget-cpu=native",HERE/"register.rs","-o",obj)
            extra.append(obj)
    (SRC/"lib.rs").write_text(lib)
    (SRC/"json.rs").write_text(original)
    entries = {}
    for p in "ab":
        key = f"{arm}_{p}"
        dest = WORK/key
        assert not dest.exists()
        start = time.monotonic()
        if arm=="shipping" and p=="a":
            shutil.copy2(WORK/arm,dest)
        else:
            order = WORK/"place.txt"
            prefix = WORK/f"prefix-{arm}-{p}.o"
            sym, = re.findall(r"^[0-9a-f]+ [tT] (\S*Parser11parse_value)$",
                              command("nm","-n",WORK/"shipping"),re.M)
            order.write_text("_place\n"+(sym+"\n" if p=="b" else ""))
            assembly(".text\n.p2align 6\n.globl _place\n.no_dead_strip _place\n_place:\n"+
                     " nop\n"*(23 if p=="b" else 16),prefix)
            flags = [f"-Clink-arg={x}" for x in [prefix,*extra]]
            command("cargo","rustc","--offline","--locked","--release","-p","ibex-vm","--bin",
                    build.DRIVER,"--",*flags,f"-Clink-arg=-Wl,-order_file,{order}",
                    env=dict(os.environ,CARGO_PROFILE_RELEASE_STRIP="none",RUSTFLAGS="-Ctarget-cpu=native",
                             CARGO_TARGET_DIR=str(WORK/"target")))
            shutil.copy2(WORK/"target/release"/build.DRIVER,dest)
        entries[key] = dict(copied=arm=="shipping" and p=="a",
                            seconds=time.monotonic()-start,sha256=build.digest(dest),
                            parser=hex(address(dest,"Parser11parse_value")))
        if arm=="register":
            entries[key]["entry"] = hex(address(dest,"_scalar_register"))
        print(key,entries[key]["parser"],flush=True)
    assert len({int(v["parser"],16)%4096 for v in entries.values()})==2
    return entries


def prepare():
    P.mkdir()
    extra = {}
    for a in ("shipping",*ADDED):
        extra.update(add(a))
        save(P/"build.json",extra)
    for p in "ab":
        (WORK/("repeat_"+p)).symlink_to("shipping_"+p)


def check():
    meta = json.loads((OUT/"build.json").read_text())
    meta.pop("shipping")
    meta.update(json.loads((P/"build.json").read_text()))
    assert set(meta)=={a+"_"+p for a in (*PROVIDERS,*ADDED,"shipping") for p in "ab"}
    expected = json.loads((OUT/"answers.json").read_text())
    for key,v in meta.items():
        assert build.digest(WORK/key)==v["sha256"]
        assert run.answers(WORK/key)==expected,key
    for p in "ab":
        assert (WORK/("repeat_"+p)).samefile(WORK/("shipping_"+p))
    print(len(meta),"images matched on all 13 cases",flush=True)


def compare(measure):
    results.ARMS = run.ARMS = build.ARMS = ALL
    results.CONTRASTS += [(arm,"shipping") for arm in ADDED]+[("k",arm) for arm in ADDED]
    run.SEED = 78493
    run.PAIRS = 42
    if measure:
        check()
        run.measure(WORK,P)
        results.summarize(P,P/"ratios.csv")
    else:
        saved = HERE/"results/placement"
        P.mkdir(exist_ok=True,parents=True)
        results.summarize(saved,P/"replay.csv")
        assert (saved/"ratios.csv").read_bytes()==(P/"replay.csv").read_bytes()


if __name__=="__main__":
    if sys.argv[2]=="--build":
        prepare()
    elif sys.argv[2]=="--measure":
        compare(True)
    elif sys.argv[2]=="--replay":
        compare(False)
    else:
        raise ValueError(sys.argv[2])
