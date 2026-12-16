"""Isolate the grammar, geometry and placement replay for cheap faults."""
from pathlib import Path
import run, re, runpy, os, sys, hashlib
from focus import focus

root = run.root
here = run.here
def original(shared=False):
    def source(files):
        return '\n'.join(re.sub('^from .* import .*$', '', (root/(p+'.lsrk')).read_text(), flags=re.M) for p in files)+'\n'
    base='vendor/base/snapshot/007/'
    body=source([base+'text',base+'libm/integral','types','shared/color','words','ratio','shapes/corner','shapes/outline','roles/platform','roles/role']+['vendor/num/'+n for n in ['records','decimal','writer','lib','digits','text','utf8']])
    body+=runpy.run_path(str(root/'shapes/oracle/provider.py'))['providers'](source)
    main=source(['gradients/'+n for n in 'geometry ramp placed grammar prelude publish'.split()])
    # Keep the original marker between selected providers and group code.
    main='\n// shape provider\n'+main
    replay=re.sub(r'(?m)^\tif mode==(9|10|11):.*\n','',(here/'replay.lsrk').read_text())
    vectors=[bytes.fromhex(line.split()[1]) for line in (here/'vectors.txt').read_text().splitlines()]
    vectors=[v for v in vectors if v[0]<=8]
    for i in range(0,len(vectors),24):
        word=''.join('\\x%02x'%c for c in b''.join(vectors[i:i+24]))
        replay+=f'\n@export_abi\nfn test_ks_gradients_{i}() -> bool:\n\tfacets fuel\n\treturn ks_replay_gradients(b"{word}")\n'
    if shared:
        replay+='\n'+re.sub('^from .* import .*$','',(root/'shared/color_tests.lsrk').read_text(),flags=re.M).replace('pub fn test_', 'fn test_')
        return focus(body+main,main,replay)+'\n'+replay
    return focus(body+main,main,replay)+replay

def unit(name):
    """Test a whole implementation file with just its relevant records."""
    code=run.isolated()
    target=(here.parent/(name+'.lsrk')).read_text()
    assert code.count(target)==1
    if name=='reader':
        tests=run.legacy_tests()
        transaction=tests[tests.index('fn ks_gt_step('):tests.index('@export_abi\nfn test_ks_gradients_0(')]
        records=(here/'replay.lsrk').read_text()
        dispatch=records[records.index('fn ks_replay_gradients('):].split('@export_abi')[0]
        dispatch=dispatch.replace('fn ks_replay_gradients(', '''fn ks_gt_record(mode,meta: u32,s,t,trace: Slice[u8]) -> bool:
	return ks_gt_transaction(s:,t:,trace:,mask: mode==3,failed: meta!=0)

fn ks_replay_gradients(''')
        selected=[bytes.fromhex(x.split()[1]) for x in (here/'vectors.txt').read_text().splitlines() if x.split()[1][:2] in ('02','03')]
        for i in range(0,len(selected),12):
            word=''.join('\\x%02x'%c for c in b''.join(selected[i:i+12]))
            dispatch+=f'\n@export_abi\nfn test_ks_reader_{i}() -> bool:\n\tfacets fuel\n\treturn ks_replay_gradients(b"{word}")\n'
        fixture=transaction+dispatch
        return focus(code+'\n'+records.split('fn ks_gt_record(')[0],target,fixture)+fixture
    render=(here/'render.lsrk').read_text()
    modes={'image':(), 'text':(9,10), 'samples':(11,)}[name]
    tests='\n'
    # Keep private contract tests by group and gather checked Rust answers.
    for block in render.split('@export_abi\n')[1:]:
        if block.startswith('fn test_ks_grad_'+name+'_') or (name=='image' and block.startswith(('fn test_ks_grad_link','fn test_ks_grad_append'))):
            tests+='@export_abi\n'+block
    batches=[]
    for line in (here/'vectors.txt').read_text().splitlines():
        v=bytes.fromhex(line.split()[1])
        if v[0] in modes: batches.append(v)
    if batches:
        dispatch={9:'ks_gt_print(h: meta,s:,t:,trace:)',10:'ks_gt_color(tag: meta,s:,t:,trace:)',11:'ks_gt_samples(meta:,s:,t:)'}
        tests+='\nfn ks_gt_record(mode,meta: u32,s,t,trace: Slice[u8]) -> bool:\n'
        for m in modes:
            tests+=f'\tif mode=={m}: return {dispatch[m]}\n'
        tests+='\treturn false\n\n'
        replay=(here/'replay.lsrk').read_text()
        tests+=replay[replay.index('fn ks_replay_gradients('):].split('@export_abi')[0]
        for i in range(0,len(batches),24):
            word=''.join('\\x%02x'%c for c in b''.join(batches[i:i+24]))
            tests+=f'\n@export_abi\nfn test_ks_gradients_{i}() -> bool:\n\tfacets fuel\n\treturn ks_replay_gradients(b"{word}")\n'
    return focus(code+'\n'+render.split('@export_abi')[0],target,tests)+tests

def digest(text):
    return hashlib.sha256(text.encode()).hexdigest()

def manual(c):
    import csv,json,writers
    cache=json.loads((here/'faults.json').read_text())
    rows=list(csv.reader((here/'mutations.tsv').read_text().splitlines(),delimiter='\t'))
    jobs={}
    for name in ['core','image','text','samples','reader']:
        src=original(True) if name=='core' else unit(name)
        subset=[r for r in rows if any(r[1] in (here.parent/(n+'.lsrk')).read_text() for n in (['geometry','ramp','placed','prelude','grammar','publish'] if name=='core' else [name]))]
        key=digest(c.report['compiler_pin']+src+repr(subset))
        item=cache.get(name,{})
        if item.get('key')!=key:
            path=c.work/(name+'_control.lsrk')
            path.write_text(src)
            test=json.loads(c.run(c.laser,'test',path,'--json'))
            assert test['arms']==c.arms and test['passed']
            items=[]
            for fault,a,b in subset:
                assert src.count(a)==1,(fault,src.count(a))
                path=c.work/('fault_'+fault+'.lsrk')
                path.write_text(src.replace(a,b))
                items.append((fault,path))
            refused=writers.refuse(items,c.run,c.laser,c.arms)
            item=dict(key=key,tests=test['passed'],arms=c.arms,refused=refused)
            cache[name]=item
            (c.work/'faults.json').write_text(json.dumps(cache,indent=2)+'\n')
        assert item['refused']==[r[0] for r in subset] and item['arms']==c.arms and item['tests']
        jobs[name]=item
    assert sorted(x[0] for x in rows)==sorted(x for v in jobs.values() for x in v['refused'])
    return jobs

if __name__=='__main__':
    text=unit(sys.argv[1]) if len(sys.argv)>1 else original()
    path=Path(os.environ['KMUTATE_ROOT'])/'sweep.lsrk'
    path.write_text(text)
    os.execv(os.environ['LASER'],[os.environ['LASER'],'test',str(path),'--json'])
