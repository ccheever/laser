"""@ref LLP 0046.040.002.001#revised-boundary — portable host trial."""
import json
from pathlib import Path
import shutil
import subprocess
import sys

import alternatives as alt
from construction import cases
from live import LASER, engine, require
from sweep import region_cases


def experiment(root, out, writer):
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
    inline=["--inline-record", "step"]
    for label, flags in [("view",inline if writer else []),("hinted",inline)]:
        code=portable
        build_writer=writer and label=="hinted"
        if build_writer:
            # The final equality and monotonicity imply the deleted test.
            # Make the second loop independent of the carry from the first.
            code=alt.edit(code," or next>edges.len","")
            code=alt.edit(code,"\n  while end-k>=2:\n    invariant k<=end",
                          "\n  while edges.len-k>=2:\n    invariant k<=edges.len")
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
    alt.build_driver(root,w,libs,borrowed=True,writer=writer)
    if writer:
        for mode in ("normal","reverse"):
            linked=subprocess.check_output(["nm","-n",w/mode],text=True)
            for line in linked.splitlines():
                if any(key in line for key in ("write_graph", "through_writer", "writer_rust", "CheckedWriter")):
                    print("producer",mode,line,flush=True)
    alt.measure(w,out,comparisons=16 if writer else 25)
    alt.summarize(out)


if __name__=="__main__":
    experiment(Path(sys.argv[1]),Path(sys.argv[2]),sys.argv[3:]==["writer"])
