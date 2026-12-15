"""Rebuild just the transitive closure of our ABI for seeded faults."""
import hashlib, os, re, subprocess, sys
from pathlib import Path
import tempfile
base=Path(os.environ["DECL_VECTORS"])
group=Path.cwd()
joined=(base/"joined.lsrk").read_text()
prefix=joined[:joined.index("record CsDeclContinuation:")]
source=prefix+"\n".join((group/f).read_text() for f in Path("sources.txt").read_text().split())
heads=list(re.finditer(r"(?m)^(?:@export_abi\n)?(?:pub )?(?:fn|record|sum|const) (\w+)",source))
units={h[1]:source[h.start():heads[i+1].start() if i+1<len(heads) else len(source)] for i,h in enumerate(heads)}
assert len(units)==len(heads)
needed=set()
exports=['cs_decl_clause','cs_decl_parse','cs_decl_step','cs_decl_query']
todo=exports.copy()
while todo:
    name=todo.pop()
    if name in needed:continue
    needed.add(name)
    body=re.sub(r'b"(?:[^"\\]|\\.)*"|//[^\n]*','',units[name])
    todo.extend(set(re.findall(r'\b\w+\b',body)) & units.keys()-needed)
closure=''.join(v for k,v in units.items() if k in needed)
out=base/'changes'/hashlib.sha256(closure.encode()).hexdigest()
out.mkdir(parents=True,exist_ok=True)
os.chdir(out)
if not Path('joined.wasm').exists():
    Path('joined.lsrk').write_text(closure)
    cmd=[os.environ['LASER'],'build','joined.lsrk','--dev','--target=wasm32']
    for name in exports: cmd.extend(['--wasm-export','laser_'+name])
    with open('compile.log','w') as log:
        proc=subprocess.run(cmd,stdout=log,stderr=subprocess.STDOUT)
    if proc.returncode:
        print(Path('compile.log').read_text()[-700:])
        raise SystemExit(proc.returncode)
for name in ['clauses.bin','trace.bin']:
    if not Path(name).exists():Path(name).symlink_to(base/name)
result=subprocess.run(['node',group/'oracle/wasm.js'],capture_output=True,text=True,timeout=60)
Path('compare.log').write_text(result.stdout+result.stderr)
print(result.stdout+result.stderr)
sys.exit(result.returncode)
