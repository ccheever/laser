"""Measure imported vs local edits and the real Ibex3 application. Darwin Arm64."""
import csv
import json
import os
from pathlib import Path
import random
import shutil
from statistics import median
import subprocess
import sys

from check import HERE, LASER, BASE, require, run, sources

BYTECODE = BASE.parents[1]/"ibex3/bytecode"


def build(w, src, prefix, laser=LASER):
    w.mkdir(exist_ok=True)
    flags = ["--symbol-prefix", prefix+"_"] if prefix else []
    report = json.loads(run(laser, "build", src, "--release", "--lean", *flags,
                            "--emit-abi", w, "--static-lib", w/"libk.a", "--json"))
    require(report["ok"] and not report.get("omitted"), report)
    print(w.name, report, flush=True)
    (w/"report.json").write_text(json.dumps(report))
    return run("llvm-objdump", "-d", w/"libk.a")


def collect(w, exe, args=()):
    with (w/"linked.s").open("w") as f:
        subprocess.run(["llvm-objdump","-d",exe], stdout=f, check=True)
    with (w/"samples.csv").open("w") as out, (w/"run.log").open("w") as log:
        subprocess.run(["/usr/bin/time","-l",exe,*args], cwd=w, stdout=out, stderr=log, check=True)
    print((w/"run.log").read_text().split("page reclaims")[0], flush=True)
    summarize(w)


def summarize(w):
    rng = random.Random(170)
    rows = {}
    with (w/"samples.csv").open() as f:
        for group, n, name, ns in csv.reader(f):
            rows.setdefault(group,{}).setdefault(name,{})[int(n)] = float(ns)
    with (w/"results.txt").open("w") as results:
        for g,data in rows.items():
            print(g, {k:round(median(x.values()),2) for k,x in data.items()}, file=results)
            pairs = ("ia/ia2 ia/la ib/lb ia/ra ib/rb ia/tuned ib/tuned" if "ia" in data
                     else "direct/guard direct/guard2 direct/flat direct/tuned direct/word direct/byte"
                     if "direct" in data else "k/k2 k/matched k/tuned")
            if "table" in data:
                pairs += " table/guard table/direct table/tuned table/byte"
            if "bounded" in data:
                pairs += " guard/guard2 bounded/guard bounded/table bounded/byte bounded/abi bounded/tuned"
            if "limited" in data:
                pairs += " bounded/limited bounded/limit_abi bounded/flat limited/byte"
            # Archived experiments still have recorded samples.
            if "remaining" in data:
                pairs += " remaining/guard remaining/bounded remaining/limited remaining/limit_abi remaining/byte"
            if "advancing" in data:
                pairs += " advancing/guard advancing/bounded advancing/limited advancing/limit_abi advancing/byte advancing/tuned advancing/flat"
            if "finishing" in data:
                pairs += " finishing/guard finishing/advancing finishing/limited finishing/finish advancing/finish"
            for pair in pairs.split():
                a,b = pair.split("/")
                x = [data[a][r]/data[b][r] for r in range(1,17)]
                dist = sorted(median(rng.choices(x,k=len(x))) for _ in range(5000))
                print(pair, "%.3f [%.3f, %.3f]"%(median(x),dist[125],dist[4874]),file=results)
    print((w/"results.txt").read_text())


def copy(w, control, before):
    w.mkdir()
    libs, mods = [], []
    for s in ["a","b"]:
        d = w/s
        sources(d,s.upper())
        for mode, src in [("i","app"),("l","local")]:
            name = mode+s
            lib = w/name
            path = d/(src+".lsrk")
            os.environ["LASER_CACHE_DIR"] = str(lib/"old-cache")
            old = build(lib,path,name,before)
            (lib/"before.s").write_text(old)
            (lib/"libk.a").unlink()
            os.environ["LASER_CACHE_DIR"] = str(lib/"new-cache")
            new = build(lib,path,name)
            require(new == build(lib,path,name), "cached instructions changed")
            (lib/"after.s").write_text(new)
            require(old == new, "before/after instructions changed for "+name)
            libs.extend(["-C", "link-arg="+str(lib/"libk.a")])
            for fn in ["split","last"]:
                module = ("provider" if fn=="split" else "app") if mode=="i" else "local"
                mods.append(f'#[path="{name}/{module}.rs"] mod {name}_{fn};')
    for fn in ["split","last"]:
        shutil.copy(control/"one"/fn,w)
        calls = []
        for tag in ["ia","ia","la","ra","ib","lb","rb","tuned"]:
            flag = str(fn=="last").lower()
            if tag=="tuned":
                calls.append("fused::<"+flag+">")
            elif tag.startswith("r"):
                calls.append("rust::<"+str(tag=="ra").lower()+","+flag+">")
            else:
                calls.append(f"|s,d,k| {tag}_{fn}::{fn}(s,d,k).unwrap() as u64")
        mods.append("const "+fn.upper()+":[Call;8] = ["+",".join(calls)+"];")
    (w/"calls.rs").write_text("\n".join(mods))
    for name in ["samples.rs","copy.rs"]:
        shutil.copy(HERE/name,w)
    subprocess.run(["rustc","+1.99.1","--edition=2024","-Copt-level=3","-Clto=fat",
                    "-Ccodegen-units=1","-Cpanic=abort","copy.rs",*libs],cwd=w,check=True)
    collect(w,w/"copy")


def variations(w):
    # Follow-up controls. Reuse the same four builds and the same oracle.
    # Never use this Clang experiment to satisfy a physical demand.
    for mode in ["inline","lto","both"]:
        out = w/mode
        out.mkdir()
        for fn in ["split","last"]:
            shutil.copy(w/fn,out)
        flags = ["--cfg","permit_inline"] if mode!="lto" else []
        for name in ["ia","la","ib","lb"]:
            if mode!="inline" and name.startswith("i"):
                for m in ["worker","provider","app"]:
                    obj = out/(name+"-"+m+".o")
                    run("/usr/bin/clang","-std=c11","-O3","-flto","-c",w/name/(m+".c"),"-o",obj)
                    flags += ["-C","link-arg="+str(obj)]
            else:
                flags += ["-C","link-arg="+str(w/name/"libk.a")]
        subprocess.run(["rustc","+1.99.1","--edition=2024","-Copt-level=3","-Clto=fat",
                        "-Ccodegen-units=1","-Cpanic=abort","copy.rs","-o",out/"copy",*flags],
                       cwd=w,check=True)
        collect(out,out/"copy")


def width_trial(w, src):
    import re
    raw = (w/"layout.bin").read_bytes()
    table = src.split("const TABLE: Slice[u8]=")[1].split("\nconst ")[0]
    require(len(raw)==512 and raw==bytes(int(x,16) for x in re.findall(r"\\x([0-9a-f]{2})",table)),
            "K and independent Rust layout differ")
    widths = [b & 15 for b in raw[::2]]
    lit = "\nconst WIDTHS: Slice[u8]=\n" + "".join(
        '  b"' + "".join(f"\\x{b:02x}" for b in widths[i:i+16]) + '"\n'
        for i in range(0,256,16))
    direct = (HERE/"last.lsrk").read_text()
    op = "TABLE.read_u16_le(as_u32(wire)<<1)&15"
    require(direct.count(op)==1,"width expression changed")
    byte = direct.replace("direct_last","byte_last").replace(op,"as_u32(WIDTHS[as_u32(wire)])")
    return src+direct+lit+byte+(HERE/'bounded.lsrk').read_text()


def ibex(w,engine):
    w.mkdir()
    sys.path.insert(0,str(BYTECODE))
    import compare
    apps = compare.fixtures(engine,engine/"target/release/ibex3c",w)
    compare.manifest(w,engine/"crates/ibex-bc",True)
    src = (BYTECODE/"decode.lsrk").read_text()
    (w/"decode.lsrk").write_text(width_trial(w,src).replace("record Boundary size 16","pub record Boundary size 16"))
    (w/"observe.lsrk").write_text((HERE/"observe.lsrk").read_text()+(HERE/"retry.lsrk").read_text())
    for file in ["retry.rs", "walk.rs", "via.rs"]:
        shutil.copy(HERE/file,w)
    app = w/"observe.lsrk"
    run(LASER,"check",app)
    run(LASER,"query","region",app,BASE/"one.lsrm","--value-input","--caller",
        "decode.decode_pcs","--project-clients","observe.last_pc",
        fail="decode.decode_pcs: imported edit parent needs u32 slices and a u32 result")
    build(w,app,"")
    shutil.copy(HERE/"pc.rs",w/"main.rs")
    shutil.copy(HERE/"samples.rs",w)
    shutil.copy(BYTECODE/"flat.rs",w)
    subprocess.run(["rustc","+1.99.1","--edition=2024","--crate-type","lib","--emit=obj",
                    "-Copt-level=3","-Cpanic=abort","via.rs"],cwd=w,check=True)
    subprocess.run(["cargo","+1.99.1","rustc","--offline","--release","--",
                    "-C","link-arg="+str(w/"libk.a"),"-C","link-arg="+str(w/"via.o")],cwd=w,check=True)
    collect(w,w/"target/release/compare",apps)


if __name__ == "__main__":
    from functools import partial
    from typed.proof import replay
    from cursor.trial import cursor
    from cursor.fields import fields, summarize_fields
    mode, *paths = sys.argv[1:]
    actions = {"fields": fields, "field-results": summarize_fields,
               "cursor-native": partial(cursor, native=True), "cursor": cursor,
               "proof": replay, "copy": copy, "variations": variations,
               "ibex": ibex, "summarize": summarize}
    actions[mode](*(Path(p).resolve() for p in paths))
