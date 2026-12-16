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
args = sys.argv[1:]
pin = subprocess.check_output([laser, '--version'], text=True).strip()
compiler=re.search(r'\bgit=([0-9a-f]{40})\b',pin)[1]
assert compiler==os.environ.get('K_PIN',compiler)
exact=os.environ.get('EXACT3_PIN') or subprocess.check_output(
    ['git','rev-parse','HEAD'],cwd=rust,text=True).strip()
assert re.fullmatch('[0-9a-f]{40}',exact)
ev = dict(compiler=compiler, laser=pin, exact3=exact,
          rustc=subprocess.check_output(['rustc','--version'], text=True).strip(),
          host=platform.platform(), rungs={'1':[], '2':[], '3':[]})
assert ev['rustc'].split()[1]=='1.100.1'

def run(rung, *cmd, cwd=work, refused=False, env=None):
    label=' '.join(map(str,cmd)).replace(laser,'$LASER').replace(str(work),'$BUILD')
    print(label, flush=True)
    p=subprocess.run(cmd, cwd=cwd, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    rec=dict(command=label, exit=p.returncode)
    if cwd==work/'limited': rec.update(directory='limited')
    ev['rungs'][str(rung)].append(rec)
    m=re.search(r'(\d+)/(\d+) (?:sites Lean-certified|CheckIr sites approved)',p.stdout)
    if not m: m=re.search(r'LEAN (\d+)/(\d+)',p.stdout)
    if m:
        rec.update(approved=int(m[1]), residual=int(m[2])-int(m[1]))
    if (p.returncode!=0)!=refused:
        print(p.stdout[-4000:])
        raise RuntimeError(label)
    return p.stdout

from source import implementation

def build():
    from native import check_owner
    limited=work/'limited'
    limited.mkdir(exist_ok=True)
    check_owner(run, limited, laser, limited=True)
    ev['rungs']['2'][-1].update(passed=1,limited=True)
    check_owner(run, work, laser)
    ev['rungs']['2'][-1]['passed']=1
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

from replay import tests
from integration import harvest, integration

def replay(source, suite, refuse=False):
    write(work/'replay.lsrk',source+suite)
    raw=run(2,laser,'test','replay.lsrk','--json',refused=refuse)
    j=json.loads(raw)
    assert set(j['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    assert j['fuel_exhausted']==0
    assert j['test_report_version']==2 and not j['entry_errors']
    e,=j['entries']
    expected=collections.Counter(re.findall(r'^(?:pub )?fn (test_\w+)\(',suite,re.M))
    assert expected==collections.Counter(t['name'] for t in e['tests'])
    assert all(t['status'] in ('passed','failed') for t in e['tests'])
    assert ev['rungs']['2'][-1]['exit']==int(refuse)
    assert e['status']=='complete' and Path(e['path']).name=='replay.lsrk'
    assert j['passed']+j['failed']==suite.count('fn test_cp_')>0
    assert j['ok']==(not refuse) and (j['failed']>0)==refuse
    ev['rungs']['2'][-1].update(passed=j['passed'],failed=j['failed'],arms=j['arms'])
    print(j['passed'], 'passed,', j['failed'], 'failed',flush=True)

def main():
    if args==['mutations']:
        from mutate import sweep
        sweep(8)
        return
    assert args in ([],['bench'],['record'],['replay'],['differential'])
    vectors=Path('oracle/vectors.tsv')
    if args==['replay']:
        replay(implementation(),tests(vectors.read_text()))
        return
    snapshot=Path(os.environ.get('CP_BASE_DIR','../../../base'))/'snapshot/007/text.lsrk'
    assert snapshot.read_bytes()==Path('vendor/base/007/text.lsrk').read_bytes()
    build()
    text=cells()+harvest(run)
    ev['rungs']['2'][-1].update(passed=5)
    if args==['record']: vectors.write_text(text)
    assert text==vectors.read_text(), 'oracle drift'
    ev['vectors']=dict(collections.Counter(r.split()[0] for r in text.splitlines()))
    suite=tests(text)
    source=implementation()
    replay(source,suite)
    write(work/'replay.lsrk',source+suite)
    run(2,laser,'build','replay.lsrk','--target=wasm32','--release','--lean','-o','replay.wasm')
    write(work/'wasm.js',Path('oracle/wasm.js').read_text())
    run(2,'node','wasm.js','replay.wasm',str(suite.count('fn test_cp_')))
    ev['rungs']['2'][-1].update(passed=suite.count('fn test_cp_'))
    for before,after in [('as_u64(index)*2','as_u64(index)*3'),
                         ('error==1 or error==2','error==3 or error==2'),
                         ('d==64','d==63'),
                         ('and same_held and same_reply','and same_held and not same_reply'),
                         ('separator=38','separator=63'),
                         ('extra<=CP_DATA_NONE-1-used','extra<CP_DATA_NONE-1-used'),
                         ('if at<writes.len:', 'if false:'),
                         ('if owned[i]==0: count+=1', 'if owned[i]==0: count+=2'),
                         ('if request==2:', 'if request==3:')]:
        assert before in source
        replay(source.replace(before,after,1),suite,True)
        ev['rungs']['2'][-1].update(mutation=[before,after],refused=True)
    from regress import trials
    extra,changed=trials()
    assert len(changed)==11
    replay(source,extra,True)
    rec=ev['rungs']['2'][-1]
    assert rec['failed']==len(changed)
    rec.update(mutation='prior survivors',tried=len(changed),refused_count=len(changed),changes=changed)
    ok=True
    if not args: ok=integration(ev)
    Path('evidence.json').write_text(json.dumps(ev,indent=2)+'\n')
    if not ok: sys.exit('integration failed, see evidence.json')

main()
