"""Combine loan checks and placement prototypes only in a temporary directory."""
import os
import re
from pathlib import Path
import sys
import tempfile

HERE = Path(__file__).resolve().parent
STARTS = Path(os.environ.get("STARTS", HERE.parent/"starts")).resolve()
sys.path.insert(0,str(STARTS))
import replay as shared


def follow(folder):
    name = folder.name
    work = folder.parent
    srcdir = HERE/name/"fresh"
    if name=="spec":
        shared.run([*shared.PYTHON,"build.py",srcdir/"refused.src",work/"refused.o"],
                   folder,reject=True)
    for tag in ("pairs","exchange","overlap"):
        src = srcdir/(tag+".src")
        obj = work/(name+"-"+tag+".o")
        exe = work/(name+"-"+tag)
        shared.run([*shared.PYTHON,"build.py",src,obj],folder)
        shared.run(["clang","-O3","-Wall","-Wextra","-Werror",HERE/"paired.c",obj,"-o",exe],folder)
        shared.run([*shared.PYTHON,"check.py",src,exe],folder)
        code = shared.run(["llvm-objdump","-d",exe],folder)
        section = code.split("<_paired>:",1)[1]
        shared.log(name,tag,section[:8500])
        symbols = shared.run(["llvm-nm","--defined-only",exe],folder)
        addresses = {symbol:int(pc,16) for pc,symbol in
                     re.findall(r"^([0-9a-f]+) T _(\w+)$",symbols,re.M)}
        calls = {int(x,16) for x in re.findall(r"\bbl\s+0x([0-9a-f]+)",section)}
        for callee in (["pair_edit","xor_step"] if name=="open" else ["pair_work"]):
            if addresses[callee] not in calls:
                raise ValueError("missing linked call to "+callee)
        if name=="open" and tag!="overlap":
            a,b = ("x21","x22") if tag=="pairs" else ("x22","x21")
            body = section.split("<_pair_edit>:",1)[1].split("<_xor_step>:",1)[0]
            ops = [f"mov\tx0, {a}",f"mov\t{a}, x0",f"add\t{b}, {b}, {a}",
                   f"str\t{b}, [", f"str\t{a}, ["]
            if any(op not in body for op in ops):
                raise ValueError(f"placement changed {tag}")
        result = shared.run([exe]+(["overlap"] if tag=="overlap" else []),folder)
        shared.log("paired",name,tag,result.strip())


def main():
    with tempfile.TemporaryDirectory() as directory:
        w = Path(directory)
        inputs = w/"cases"
        shared.cases.write(inputs)
        guards = w/"overlap"
        shared.cases.write(guards,overlap=True)
        libs = shared.controls(w)
        for name in ("spec","open"):
            folder = shared.overlay(STARTS/name,w)
            shared.run(["patch","-f","-p1","-i",HERE/name/"second.patch"],folder)
            follow(folder)
            for phase in ("partition","overlap","public"):
                shared.log("probe",name,phase)
                shared.evaluate(folder,w/("shared-"+name+"-"+phase),libs,
                                guards if phase=="overlap" else inputs,phase,phase=="public")


if __name__=="__main__":
    main()
