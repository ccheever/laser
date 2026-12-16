"""Access group runner. Share the lead's vector format and native comparison."""
import os, sys, re, json, shutil, platform
from pathlib import Path
sys.path.insert(0,str(Path("../oracle").resolve()))
mode=sys.argv[1] if len(sys.argv)>1 else "check"
if mode=="bench": sys.argv[1]="test"
import group as g
from group import S,run,laser,rust

def bench():
    ticks=(rust/"gpu/vulkan/src/timestamps.rs").read_text()
    (S/"conversion.rs").write_text(ticks[ticks.index("pub(super) fn convert_ticks"):].split("#[cfg(test)]")[0])
    shutil.copyfile("oracle/bench.rs",S/"bench.rs")
    run(["rustc","--edition=2024","-O",S/"bench.rs","-L",S,"-lstatic=unit","-o",S/"bench"],"benchmark-build")
    print(run([S/"bench"],"samples"))

if mode=="bench":
    g.build()
    bench()
else:
    g.main()
