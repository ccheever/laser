"""Build and replay the session data slice from an isolated scratch directory."""
import collections
import json
import os
from pathlib import Path
import platform
import re
import subprocess
import sys
from tree import work, rust, src, write

laser = os.environ['LASER']
root = Path.cwd()
args = sys.argv[1:]
pin = subprocess.check_output([laser, '--version'], text=True).strip()
assert os.environ['K_PIN'] in pin
ev = dict(compiler=os.environ['K_PIN'], laser=pin, exact3=os.environ['EXACT3_PIN'],
          rustc=subprocess.check_output(['rustc','--version'], text=True).strip(),
          host=platform.platform(), rungs={'1':[], '2':[], '3':[]})
assert ev['rustc'].split()[1]=='1.100.1'

def run(rung, *cmd, cwd=work, refused=False, env=None):
    label=' '.join(map(str,cmd)).replace(laser,'$LASER').replace(str(work),'$BUILD')
    print(label, flush=True)
    p=subprocess.run(cmd, cwd=cwd, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    rec=dict(command=label, exit=p.returncode)
    ev['rungs'][str(rung)].append(rec)
    m=re.search(r'(\d+)/(\d+) (?:sites Lean-certified|CheckIr sites approved)',p.stdout)
    if m:
        rec.update(approved=int(m[1]), residual=int(m[2])-int(m[1]))
    if (p.returncode!=0)!=refused:
        print(p.stdout[-4000:])
        raise RuntimeError(label)
    return p.stdout

def implementation():
    return '\n'.join(Path(f).read_text() for f in Path('join.txt').read_text().splitlines())

def build():
    write(work/'cpdata.lsrk',implementation())
    run(1,laser,'verify','cpdata.lsrk','--lean')
    run(1,laser,'build','cpdata.lsrk','--release','--lean','--emit-abi','abi','--static-lib','abi/libcpdata.a')
    run(1,laser,'build','cpdata.lsrk','--target=wasm32','--release','--lean','-o','cpdata.wasm')

def cells():
    data=(rust/src/'state/data.rs').read_text()
    ref=data[data.index('pub(super) fn mutation_cell'):].split('\n}')[0]+'\n}'
    fixture=(rust/src/'state/data_work_tests.rs').read_text().split('fn mutation_turns_visit_only_the_edited_mutation()')[1]
    counts=re.search(r'for n in (\[[0-9, ]+\])',fixture)[1]
    write(work/'cells.rs','mod reference {\n'+ref+'\n}\ninclude!("abi/cpdata.rs");\n'+
          'const COUNTS: [usize;2]='+counts+';\n'+Path('oracle/cells.rs').read_text())
    run(2,'rustc','--edition=2021','-O','cells.rs','-Lnative=abi','-lstatic=cpdata','-o','cells')
    if args==['bench']:
        p=subprocess.Popen(['./cells','bench'],cwd=work,stdout=subprocess.PIPE,text=True)
        _,status,usage=os.wait4(p.pid,0)
        p.returncode=os.waitstatus_to_exitcode(status)
        assert p.returncode==0
        rows=[list(map(int,r.split())) for r in p.stdout.read().splitlines()]
        bench=dict(workload='million mutation cell addresses',columns=['rust_ns','k_ns','checksum'],
                   samples=rows,peak_rss_bytes=usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024))
        print(json.dumps(bench))
        Path('baseline.json').write_text(json.dumps(bench,indent=2)+'\n')
        sys.exit(0)
    return run(2,'./cells')

def tests(text):
    groups=collections.defaultdict(list)
    for line in text.splitlines():
        kind,*a,expected=line.split()
        if kind=='cell':
            expr=f'cp_data_mutation_cell(start: {a[0]}, index: {a[1]}, failed: {int(a[2])==1})'.replace('True','true').replace('False','false')
        elif kind=='step':
            expr=f'cp_data_rearm(due: {a[0]}, error: {a[1]})'
            expected=['false','true'][int(expected)]
        else: raise ValueError(line)
        groups[kind].append(f'\tif {expr}!={expected}: return false\n')
    result=''
    for kind,cases in groups.items():
        for k in range(0,len(cases),25):
            result+=f'\npub fn test_cp_data_{kind}_{k}() -> bool:\n\tfacets fuel\n'+''.join(cases[k:k+25])+'\treturn true\n'
    return result

def replay(source, suite, refuse=False):
    write(work/'replay.lsrk',source+suite)
    raw=run(2,laser,'test','replay.lsrk','--json',refused=refuse)
    j=json.loads(raw)
    e,=j['entries']
    assert e['status']=='complete' and Path(e['path']).name=='replay.lsrk'
    assert j['passed']+j['failed']==suite.count('fn test_cp_')>0
    assert j['ok']==(not refuse) and (j['failed']>0)==refuse
    ev['rungs']['2'][-1].update(passed=j['passed'],failed=j['failed'])
    print(j['passed'], 'passed,', j['failed'], 'failed',flush=True)

def main():
    build()
    text=cells()
    vectors=Path('oracle/vectors.tsv')
    if args==['record']: vectors.write_text(text)
    assert text==vectors.read_text(), 'oracle drift'
    ev['vectors']=dict(collections.Counter(r.split()[0] for r in text.splitlines()))
    suite=tests(text)
    source=implementation()
    replay(source,suite)
    for before,after in [('as_u64(index)*2','as_u64(index)*3')]:
        assert source.count(before)==1
        replay(source.replace(before,after),suite,True)
        ev['rungs']['2'][-1].update(mutation=[before,after])
    Path('evidence.json').write_text(json.dumps(ev,indent=2)+'\n')

main()
