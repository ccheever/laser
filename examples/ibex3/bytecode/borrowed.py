"""@ref LLP 0046.040.002.001#revised-boundary — portable host trial."""
import json
import os
import re
from pathlib import Path
import shutil
import subprocess
import sys

import alternatives as alt
from construction import cases
from live import LASER, engine, require
from sweep import region_cases


def experiment(root, out, writer, fields=()):
    w = Path.cwd()
    libs = engine(root)
    apps = [w/(name+".ibc") for name in alt.APPS]
    for app in apps:
        subprocess.run([libs["ibex3c"],root/f"bench/apps/{app.stem}.tsx","-o",app],check=True)
    region_cases(w,root,libs,apps)
    cases(w)
    source = (w/"view.lsrk").read_text()
    # Select the portable row body explicitly in both programs.
    portable = "".join(line for line in source.splitlines(True) if "unsafe asm" not in line)
    require(source.count("unsafe asm")==1, "row implementation changed")
    if writer and not fields and "LASER_EXTENT_BEFORE" in os.environ:
        return extents(root, out, libs, portable)
    inline=["--inline-record", "step"]
    for label, flags in [("view",inline if writer else []),("hinted",inline)]:
        code=portable
        build_writer=writer and label=="hinted"
        if build_writer:
            code=normalized(code)
        (w/(label+".lsrk")).write_text(code)
        abi = w/(label+"_abi")
        lib = w/("lib"+label+".a")
        info = json.loads(subprocess.check_output([
            LASER,"build",label+".lsrk","--borrowed-view","--release","--symbol-prefix",label+"_",
            "--emit-abi",abi,"--static-lib",lib,"--json",*flags,*(["--checked-writer"] if build_writer else [])]))
        require(info["verification_mode"]=="lean4" and info["assembly"] is None,info)
        spec = info["borrowed_view"]
        require(spec["checked_writer"]==build_writer, spec)
        require(spec["validator"]=="valid" and spec["methods"]==["solve","pass_limit","quick"],spec)
        require(spec["private_prefix"] not in (abi/(label+".h")).read_text(),"private C declaration")
        require(info.get("trusted_inline_record_hints",[])==flags[1:],"wrong hint")
        symbols=subprocess.check_output(["nm",lib],text=True)
        require(("_"+label+"_step" in symbols)==(not flags),"unexpected step symbol")
        shutil.copy(abi/(label+".rs"),w)
        print(label,info,flush=True)
        subprocess.run(["clang","-O3","-std=c11","-fno-strict-aliasing","-fstack-usage",
                        "-c",abi/(label+".c"),"-o","estimate.o"],check=True)
        subprocess.run(["size",lib],check=True)
        print((w/"estimate.su").read_text(),flush=True)
    alt.build_k(w)
    if fields:
        from construction import check, compile_arm, family_method
        reuse = tuple(fields[::4]) == ("prior","scanned","loaded","walked","reused")
        packed = tuple(fields[::4]) == ("authored","packed")
        adjacent = tuple(fields[::4]) == ("authored","incumbent")
        authored = adjacent or packed or tuple(fields[::4]) == ("authored",)
        require(authored or reuse or tuple(fields[::4])==("prior","scanned","loaded"), "entry trial arms")
        family = {} if packed or adjacent else None
        objects = []
        for i in range(0,len(fields),4):
            check(w,*fields[i:i+4])
            objects.extend(compile_arm(w,fields[i],family))
        if family is not None:
            # @ref LLP 0046.044.010#revision — bind whole, named symbols
            # only. The compiler owns every method and the common view.
            rust = (w/"family.in").read_text()
            for tag, stem in family.items():
                for slot, target in [("call","quick"), ("rescan","rescan")]:
                    marker = "@writer_"+slot+"_"+family_method(tag)+"@"
                    rust = alt.edit(rust, marker, stem+"_"+target)
            require("@writer_" not in rust,"unbound method")
            (w/"authored.rs").write_text(rust)
        subprocess.run(["ar","rcs","libentryfields.a",*objects],check=True)
        alt.build_driver(root,w,libs,borrowed=True,writer=True,fields=True,reuse=reuse,authored=authored,packed=packed,adjacent=adjacent)
        alt.measure(w,out,comparisons=17 if packed else 12 if authored else 43 if reuse else 25)
        return alt.summarize(out)
    alt.build_driver(root,w,libs,borrowed=True,writer=writer)
    if writer:
        for mode in ("normal","reverse"):
            linked=subprocess.check_output(["nm","-n",w/mode],text=True)
            for line in linked.splitlines():
                if any(key in line for key in ("write_graph", "through_writer", "writer_rust", "CheckedWriter")):
                    print("producer",mode,line,flush=True)
    alt.measure(w,out,comparisons=16 if writer else 25)
    alt.summarize(out)


def normalized(code):
    # The final equality and monotonicity imply the deleted test.
    # Make the second loop independent of the carry from the first.
    code = alt.edit(code, " or next>edges.len", "")
    return alt.edit(code, "\n  while end-k>=2:\n    invariant k<=end",
                    "\n  while edges.len-k>=2:\n    invariant k<=edges.len")


# @ref LLP 0046.040.002.003#review-revision — arrange the compiler,
# source and request independently. The old compiler rejects the
# combination of a minimum length with a placement request.
def extents(root, out, libs, portable):
    w = Path.cwd()
    before = Path(os.environ["LASER_EXTENT_BEFORE"])
    require(before.is_absolute() and not before.samefile(LASER), "prior compiler")
    plain = normalized(portable)
    guarded = alt.edit(plain, "  let k0=kill[0]",
                       "  requires kill.len>=4\n  requires usebits.len>=4\n  let k0=kill[0]")
    variants = {
        "view": (before, plain, True), "hinted": (LASER, guarded, True),
        "proved": (LASER, plain, True), "prior": (before, plain, False),
        "current": (LASER, plain, False), "oldreq": (before, guarded, False),
        "newreq": (LASER, guarded, False), "forced": (LASER, guarded, True),
    }
    for label, (exe, source, hint) in variants.items():
        (w/(label+".lsrk")).write_text(source)
        abi = w/(label+"_abi")
        lib = w/("lib"+label+".a")
        flags = ["--inline-record","step"] if hint else []
        if label=="forced":
            flags.append("--force-all-checks")
        info = json.loads(subprocess.check_output([
            exe,"build",label+".lsrk","--borrowed-view","--checked-writer","--release",
            "--symbol-prefix",label+"_","--emit-abi",abi,"--static-lib",lib,"--json",*flags]))
        require(info["verification_mode"]=="lean4" and info["assembly"] is None,info)
        require(info["borrowed_view"]["checked_writer"],info)
        require(info.get("trusted_inline_record_hints",[])==(["step"] if hint else []),info)
        shutil.copy(abi/(label+".rs"),w)
        text = (abi/(label+".c")).read_text()
        for fn in ("solve", "run", "step"):
            body = text.rsplit("uint32_t "+label+"_"+fn+"(",1)[1].split("\n}")[0]
            print("guards", label, fn, body.count("return LASER_TRAP_BOUNDS"),
                  body.count("return LASER_TRAP_CONTRACT"),flush=True)
        subprocess.run(["size",lib],check=True)
    alt.build_k(w)
    alt.build_driver(root,w,libs,borrowed=True,writer=True,extents=tuple(variants)[2:])
    for mode in ("normal","reverse"):
        asm = subprocess.check_output(["llvm-objdump","-d","--no-show-raw-insn",w/mode],text=True)
        for label, (_, _, hint) in variants.items():
            for fn in ("solve","run","step"):
                sym = "<_"+label+"_"+fn+">:"
                if fn != "step":
                    require(sym in asm, sym)
                elif hint:
                    require(sym not in asm, sym)
                if sym in asm:
                    body = asm.split(sym)[1].split("\n\n")[0]
                    ops = re.findall(r"^\s*[0-9a-f]+:\s+([a-z0-9.]+)",body,re.M)
                    require(ops,sym)
                    cond = sum(op.startswith(("b.","cb","tb")) for op in ops)
                    print("linked",mode,label,fn,len(ops),cond,ops.count("bl"),flush=True)
    alt.measure(w,out,comparisons=44)
    alt.summarize(out)


if __name__=="__main__":
    fields = sys.argv[3:4] == ["fields"]
    experiment(Path(sys.argv[1]),Path(sys.argv[2]),fields or sys.argv[3:]==["writer"],
               sys.argv[4:] if fields else ())
