"""Reduced development run. This never writes evidence."""
from pathlib import Path
import sys,os,shutil
unit=sys.argv.pop()
sys.path.insert(0,str(Path(__file__).resolve().parents[2]/"oracle"))
import check as c,run,bypass
from overlay import apply
here=Path(__file__).parent
abi=c.abi
body=run.code()
src=c.work/"style.lsrk"
src.write_text(body)
c.run(c.laser,"build",src,"--release","--emit-abi",abi,"--static-lib",abi/"libstyle.a","--json")
bypass.instrument(abi/"style.rs")
c.run("rustc","-O","--edition=2021","--crate-name","laser_style","--crate-type","rlib",
        abi/"style.rs","-Lnative="+str(abi),"-lstatic=style","--out-dir",abi)
flags=f"-Ldependency={abi} --extern=laser_style={abi}/liblaser_style.rlib"
env=dict(RUSTFLAGS=flags,RUSTDOCFLAGS=flags)
dest=c.work/"integrated"
for path in ["profiled.rs","wide.rs","wide/reclaim.rs","wide/marks.rs","color_parse.rs"]:
    rel=Path("kernel/style/src/style")/path
    shutil.copy(c.rust/rel,dest/rel)
apply(dest)
shutil.copy(here/"examples.rs",dest/"kernel/style/examples/colors.rs")
ex=c.work/"stock/kernel/style/examples/colors_generated.rs"
ex.write_text((here/"grammar.rs").read_text().replace('1_000_000usize','4096usize'))
try:
    print(unit,c.cargo("stock","run","-p","exact-kernel-style","--example",ex.stem,env=env),flush=True)
finally:
    ex.unlink()
out=c.cargo("integrated","run","-p","exact-kernel-style","--example","colors",env=env)
assert out==(here/"vectors.txt").read_text()
print(len(out.splitlines()),"vectors matched")
