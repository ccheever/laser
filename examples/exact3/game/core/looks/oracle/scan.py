"""Re-use a checked replay directory for the independent kmutate pass."""
import csv, os, re, subprocess, sys
from pathlib import Path
import fixtures
group=Path(__file__).resolve().parent.parent
work=Path(sys.argv[1]).resolve()
lib=(work/'replay_lib.lsrk' if (work/'replay_lib.lsrk').exists() else work/'looks.lsrk').read_text()
raw=(work/'testlooks.lsrk').read_text()
assert raw.startswith(lib) and (work/'vectors.txt').read_bytes()==(group/'oracle/vectors.txt').read_bytes()
tests=raw[len(lib):]
cases='\n'.join(fixtures.cases((group/'oracle/messages.txt').read_text(),(group/'oracle/private.txt').read_text()))
extra=(group/'oracle/fixtures.lsrk').read_text()+'\n'+cases+'\n'
modules={
    'restarts':'observer summary', 'name_work':'names', 'limit':'limit', 'tracks':'track',
    'decisions':'ordinal', 'log_window':'serial', 'directory':'names', 'spare_index':'spare',
    'rows':'hints proof abort retirement', 'transaction':'hints proof abort retirement',
    'proof':'proof abort retirement', 'publish':'projection',
}
def join(file):
    base=(group.parent/'types.lsrk').read_text()+(group.parent/'vendor/game/data/text.lsrk').read_text()
    if file=='spare_index':
        import spare
        base='\n'.join(spare.replay((group/'oracle/spare.txt').read_text()))+'\n'
    if file=='directory':
        base+=(group/'name_work.lsrk').read_text()+(group/'oracle/name_tests.lsrk').read_text().split('pub fn test_')[0]
    if file=='log_window': base+=(group/'decisions.lsrk').read_text()
    if file=='tracks': base+=(group.parent/'motion/sampling.lsrk').read_text()
    if file in ('rows','transaction','proof'):
        for other in ['decisions','rows','transaction','proof']:
            if file!=other: base+=(group/(other+'.lsrk')).read_text()
        base+=(group/'oracle/row_tests.lsrk').read_text()+(group/'oracle/proof_tests.lsrk').read_text().split('pub fn test_gc_looks_proof')[0]
        base+='fn gc_looks_test_retirement'+(group/'oracle/proof_tests.lsrk').read_text().split('fn gc_looks_test_retirement')[1].split('pub fn test_gc_looks_abort')[0]
        base+=(group/'oracle/retirement.lsrk').read_text()+extra.split('// A no-decoder')[0]+extra[extra.index('fn gc_looks_fixture_edit'):].split('pub fn test_gc_looks_mismatch')[0]
    if file=='publish':
        for other in ['name_work','limit','decisions','rows']:
            base+=(group/(other+'.lsrk')).read_text()
        base+=re.search(r'^const GC_LOOKS_HUD: .*$',tests,re.M)[0]+'\n'
        base+=extra[extra.index('// A no-decoder'):extra.index('fn gc_looks_fixture_edit')]+extra[extra.index('pub fn test_gc_looks_mismatch'):]
    if file=='name_work': base+=(group/'oracle/name_tests.lsrk').read_text().split('pub fn test_')[0]
    if file=='restarts': base=(group/'oracle/summary_tests.lsrk').read_text()
    for part in re.split(r'(?=^pub fn test_gc_looks_)',tests,flags=re.M):
        if any(part.startswith('pub fn test_gc_looks_'+p) for p in modules[file].split()):
            base+=re.split(r'\n(?=\S)',part)[0]+'\n'
    boundary=group/'oracle'/('edges_'+file+'.lsrk')
    if boundary.exists(): base+=boundary.read_text()
    return base
with (group/'mutation-survivors.tsv').open() as f:
    equivalents=list(csv.DictReader(f,delimiter='\t'))
unexpected=[]
for file in sys.argv[2:] or modules:
    root=work/('scan-'+file)
    root.mkdir(exist_ok=True)
    name=file+'.lsrk'
    (root/name).write_bytes((group/name).read_bytes())
    (root/'check.txt').write_text(join(file))
    command='cat '+name+' check.txt > run.lsrk && "$LASER" test run.lsrk'
    if os.getenv('K_CHECK_ENV'): command='. "$K_CHECK_ENV" && '+command
    print('scanning',file,flush=True)
    (work/(file+'.tsv')).unlink(missing_ok=True)
    p=subprocess.run(['kmutate',name,'--root','.', '--out',str(work/(file+'.tsv')),'--run',command],
         cwd=root,env=dict(os.environ,TMPDIR=str(work)))
    with (work/(file+'.tsv')).open() as f:
        rows=list(csv.DictReader(f,delimiter='\t'))
    assert p.returncode in (0,1) and len(rows)==40
    for row in rows:
        if row['result']=='refused': continue
        if row['result']=='SURVIVED' and any(all(row[k]==item[k] for k in ('file','line','was','became'))
                                             for item in equivalents): continue
        unexpected.append(row)
if unexpected: raise SystemExit(f'Unresolved mutations: {unexpected}')
