"""Single-file replay and differential used inside kmutate's copy."""
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import cost_build

unit=Path('map/component_costs.lsrk')
directed=[
    ('.take(b.size))<0','.take(b.size))>0'),
    ('(root and i==0) or present==1','present==1'),
    ('if prior==code:', 'if as_u32(prior)==as_u32(code):'),
    ('c.size==size and names.eq_at(c.first,name)','c.size==size'),
    ('0..<regions.len:', '1..<regions.len:'),
    ('if i<owners.len:', 'if i+1<owners.len:'),
    ('return a.total>b.total','return a.total<b.total'),
    ('handlers[start+j]', 'handlers[start]'),
]

def probe(mode,source,work,log):
    laser=os.environ['LASER']
    shutil.copyfile('vendor/base/text.lsrk',work/'text.lsrk')
    code='from "text.lsrk" import base_validate, base_compare\nconst CLI_LOC_NONE: u32=0xffffffff\n'+source
    tests=Path('oracle/costs.lsrk').read_text()
    (work/'cases.lsrk').write_text(code+'\n'+tests)
    def run(args):
        p=subprocess.run(args,cwd=work,env=dict(os.environ,LOC_WORK=str(work)),
                         stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        (work/'last.log').write_text(p.stdout)
        return p
    result=run([laser,'test','cases.lsrk','--json','--native-timeout-ms','120000'])
    report=json.loads(result.stdout)
    entry,=report['entries']
    assert report['test_report_version']==2 and entry['path']=='cases.lsrk'
    assert entry['status'] not in ('invalidated','timeout') and not report['fuel_exhausted'],entry
    if entry['status']=='rejected':
        assert result.returncode and 'LSR' in entry['error'],entry
        log.update(stage='compiler',error=entry['error'].splitlines()[0][:220])
        return 1
    assert entry['status']=='complete' and report['entry_errors']==0,entry
    assert sorted(t['name'] for t in entry['tests'])==sorted(re.findall(r'(?m)^pub fn (test_\w+)\(',tests))
    assert all(t['status'] in ('passed','failed') for t in entry['tests'])
    log.update(stage='replay',failed=[t['name'] for t in entry['tests'] if t['status']=='failed'])
    assert len(log['failed'])==report['failed']
    assert (not result.returncode)==report['ok']==(not log['failed'])
    if result.returncode or mode!='full':
        return result.returncode
    (work/'loc.lsrk').write_text(code)
    run([laser,'build','loc.lsrk','--release','--static-lib','libloc.a','--emit-abi','abi']).check_returncode()
    cost_build.prepare(work,Path(os.environ['RUST_TREE']).resolve())
    run(['rustc','@'+os.environ['LOC_COST_ARGS'],str(Path('oracle/cost_driver.rs').resolve()),
         '-L',str(work),'-lstatic=loc','-o','driver']).check_returncode()
    result=run([work/'driver'])
    log.update(stage='generated')
    if result.returncode:
        assert 'panicked' in result.stdout,result.stdout[:300]
        log['error']=result.stdout[-400:]
    else:
        log.update(json.loads(result.stdout))
        assert log['plans']==log['node_maps']==1_000_000
    return result.returncode

if __name__=='__main__':
    mode=sys.argv[1]
    label=Path.cwd().name+'-'+mode
    source=unit.read_text()
    if mode.startswith('m'):
        label=mode
        old,new=directed[int(mode[1:])-1]
        assert source.count(old)==1,old
        source=source.replace(old,new)
        if mode=='m3':
            # A new key requires the same change in its hash.
            source=source.replace('let x=code^(code>>33)','let x=as_u64(as_u32(code))')
    root=Path(os.environ['LOC_LOGS'])
    log=dict(sha256=hashlib.sha256(source.encode()).hexdigest())
    with tempfile.TemporaryDirectory(dir=root) as tmp:
        try:
            status=probe(mode,source,Path(tmp),log)
        except Exception:
            if (Path(tmp)/'last.log').exists():
                shutil.copyfile(Path(tmp)/'last.log',root/(label+'.error'))
            raise
    log['exit']=status
    (root/(label+'.json')).write_text(json.dumps(log)+'\n')
    sys.exit(status)
