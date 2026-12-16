import json
import os
from pathlib import Path
import platform
import statistics
import subprocess

from audit import identity
from contextlib import redirect_stdout
import sys
with redirect_stdout(sys.stderr):
    version = identity()
root = Path.cwd()
work = Path(os.environ['TMPDIR'])/'measure'
work.mkdir(exist_ok=True)
def run(*args):
    return subprocess.check_output(args,cwd=work,text=True)

src = (Path(os.environ['RUST_TREE'])/'text/engine/src/lines/paint/fast.rs').read_text()
loop = src[src.index('        if !rtl {',src.index('fn logical_used(')):src.index('\n    }\n    pen - origin')]
body = (root/'oracle/bench.rs').read_text()
for name,ty in [('stock','Glyph'),('packed','Pair')]:
    body += f'\n#[inline(never)] fn {name}(mut pen:f64,run_glyphs:&[{ty}],rtl:bool)->f64{{\n'+loop+'\npen}\n'
(work/'bench.rs').write_text(body)
from groups import fragment, members
import runpy
support = runpy.run_path(str(root/'oracle/stage.py'))['support']
(work/'kernel.lsrk').write_text('\n'.join(fragment(p) for p in [*(root.parent/x for x in support),*members('paint')]))
run(os.environ['LASER'],'build','kernel.lsrk','--target=native64','--lean','--release','--emit-abi','abi')
run('clang','-O3','-ffp-contract=off','-c','abi/kernel.c','-o','kernel.o')
run('ar','rcs','libkernel.a','kernel.o')
run('rustc','--edition=2021','-O','--crate-type=rlib','--crate-name','engine_k','abi/kernel.rs','-Lnative=.','-lstatic=kernel')
run('rustc','--edition=2021','-O','bench.rs','--extern','engine_k=libengine_k.rlib','-Lnative=.')
memory,*samples = run('./bench').splitlines()
report = dict(laser_version=version,host=platform.platform(),compiler=os.environ['K_PIN'],rustc=run('rustc','--version').strip(),
              bytes=dict(zip(['glyphs','projection'],map(int,memory.split()))),
              columns=['stock','packed','K','K_with_copy','stock_control'])
for key,flag in [('ltr','false'),('rtl','true')]:
    rows=[json.loads(r.split(' ',1)[1]) for r in samples if r.startswith(flag)]
    ratios={}
    for name,a,b in [('kernel',2,1),('adapter',3,0),('noise',4,0)]:
        values=[r[a]/r[b] for r in rows]
        ratios[name]=[min(values),statistics.median(values),max(values)]
    report[key]=dict(ns=rows,min_median_max=ratios)
from layout import measure
report["layouts"]=measure(root,work)
print(json.dumps(report,indent=2))
