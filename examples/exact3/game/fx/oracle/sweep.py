"""Rejoin the copy supplied by kmutate, including the possibly edited definition.
Only immutable vendor shader expansions come from the preceding check.sh build.
"""
import os,re,sys,subprocess,tempfile
from pathlib import Path
from source import source_tests

root=Path.cwd()
vendor=Path(os.environ.get('FX_WORK',Path(os.environ['CARGO_TARGET_DIR'])/'fx-work'))
gold=Path('oracle/vectors')
laser=os.environ['LASER']
def literal(b):
    return 'b"'+''.join('\\x%02x'%i for i in b)+'"'
def run(*a):
    subprocess.run(a,cwd=w,check=True,stdout=subprocess.DEVNULL,timeout=20 if a[0] in ('./limited_test','./check') else 300)
def portable(s):
    for p in sorted(gold.glob('*.bin')):
        s+='\nconst FX_'+p.stem.upper()+': Slice[u8]='+literal(p.read_bytes())+'\n'
    s+='\n'.join(Path('oracle',p+'.lsrk').read_text() for p in ('replay','content','state','boundary'))
    s+=source_tests(gold,literal,(gold/'values.txt').read_text())
    for p in sorted(Path('oracle').glob('probe*.lsrk')):
        s+='\n'+p.read_text()
    names=re.findall(r'^pub fn (test_fx_\w+)\(',s,re.M)
    assert names and len(names)==len(set(names))
    (w/'replay.lsrk').write_text(s.replace('pub fn test_fx_','@export_abi\npub fn test_fx_'))
    run(laser,'build','replay.lsrk','--dev','--lean','--force-all-checks','--emit-abi','abi')
    body='#include <stdint.h>\n#include <stdbool.h>\n'
    body+=''.join('extern uint32_t laser_'+n+'(bool *);\n' for n in names)
    if os.environ.get('FX_FILE')=='reading.lsrk': body+='extern uint32_t laser_fx_digest(uint64_t *);'
    body+='int main(void){bool ok=false;\n'
    for i,n in enumerate(names):
        body+=f'if (laser_{n}(&ok) || !ok) return {i+1};\n'
    if os.environ.get('FX_FILE')=='reading.lsrk':
        digest=(gold/'values.txt').read_text().splitlines()[0]
        body+=f'uint64_t d=0; if (laser_fx_digest(&d) || d!=0x{digest}ULL) return 98;'
    (w/'main.c').write_text(body+'return 0;}\n')
    run('clang','-O0','-ffp-contract=off','main.c','abi/replay.c','-lm','-o','check')
    run('./check')

with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as d:
    w=Path(d)
    s='\n'.join(((vendor if f.startswith('part') and f[4].isdigit() else root)/f).read_text()
                 for f in Path('order').read_text().splitlines())
    if os.environ.get('FX_FILE') in ('owner.lsrk','table_row.lsrk'):
        import owner
        owner.build(run,laser,w,s,dev=True)
        owner.probe(run,root,w,laser)
    else: portable(s)
