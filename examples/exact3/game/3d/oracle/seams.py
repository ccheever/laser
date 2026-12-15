"""Compile the published boundary as sibling modules, and retest it in the join."""
import hashlib, json, re, shutil
from pathlib import Path

root=Path(__file__).resolve().parent.parent
shared=root/'shared'

def modules():
    return [shared/name for name in (shared/'sources.order').read_text().split()]

def joined(tests=False):
    parts=[]
    for module in modules():
        p=module.with_name(module.stem+'_tests.lsrk') if tests else module
        parts.append(re.sub('(?m)^from .*\n','',p.read_text()))
    return '\n'.join(parts)+'\n'

def verify(work,run,laser,replay=False):
    dest=work/'shared'
    dest.mkdir()
    shutil.copy(root/'types.lsrk',dest)
    for module in modules(): shutil.copy(module,dest)
    result={}
    for module in modules():
        suite=module.with_name(module.stem+'_tests.lsrk')
        shutil.copy(suite,dest)
        names=re.findall(r'(?m)^pub fn (test_g3_\w+)\(',suite.read_text())
        assert names
        if not replay:
            test=json.loads(run(laser,'test',suite.name,'--json',cwd=dest))
            assert test['ok'] and test['passed']==len(names) and len(test['arms'])==3
            test.pop('elapsed_ms',None)
        else: test={}
        run(laser,'build',suite.name,'--release','--lean','--target=wasm32','-o','suite.wasm',cwd=dest)
        run('node',root/'oracle/wasm.mjs',*['laser_'+name for name in names],cwd=dest)
        test.update(wasm=len(names),sha256=hashlib.sha256(module.read_bytes()).hexdigest())
        abi=module.with_suffix('.mjs')
        if abi.exists():
            wasm=module.with_suffix('.wasm').name
            run(laser,'build',module.name,'--release','--lean','--target=wasm32','-o',wasm,cwd=dest)
            run('node',abi,cwd=dest)
            test['abi_checks']=abi.name
        result[module.stem]=test
    return result

mutations=[
    ('G3ModelWork(batches: 0, visits: 0)','G3ModelWork(batches: 0, visits: 1)'),
    ('if event==0:\n\t\tdelta.batches','if event!=0:\n\t\tdelta.batches'),
    ('delta.batches=delta.batches+count','delta.batches=count'),
    ('delta.visits=delta.visits+count','delta.visits=count'),
    ('if development:\n\t\tlet batches=work.batches','if not development:\n\t\tlet batches=work.batches'),
    ('work.batches+delta.batches','work.visits+delta.batches'),
    ('work.visits+delta.visits','work.visits+delta.batches'),
]

# A seeded adapter fault must reach a comparison in the original Rust test.
# Return success with untouched memory for edits, so checking ABI status alone
# is insufficient. A zero constructor instead receives a poisoned first field.
seeds={
    'g3_model_work_new': 'G3ModelWork { batches: 1, visits: 0 }',
    'g3_model_work_note': 'true',
    'g3_model_work_publish': 'true',
}
cases=[
    ('stand_ins::a_steady_frame_gives_a_batch_only_where_an_owner_draws',
     'batches of', ['g3_model_work_new','g3_model_work_note','g3_model_work_publish']),
]

def instrument(binding):
    for name,answer in seeds.items():
        binding,n=re.subn(r'(?m)^pub fn '+name+r'\([^{]*?\{',lambda m:m[0]+f'''
    if std::env::var_os("G3_SEAM_SKIP").as_deref()==Some(std::ffi::OsStr::new("{name}")) {{
        eprintln!("skipping {name}");
        return Ok({answer});
    }}''',binding)
        assert n==1,name
    return binding

def exercise(run,game):
    result={}
    for test,comparison,names in cases:
        args=['cargo','test','--offline','--locked','-p','exact-game-3d',
              '--test','suite','--',test,'--exact','--test-threads=1']
        normal=run(*args,cwd=game,merged=True)
        assert 'test '+test+' ... ok' in normal and '1 passed; 0 failed' in normal,normal[-800:]
        for name in names:
            out=run('env','G3_SEAM_SKIP='+name,*args,cwd=game,refuse=True,merged=True)
            assert 'skipping '+name in out and 'test '+test+' ... FAILED' in out,out[-1200:]
            assert comparison in out and '0 passed; 1 failed' in out,out[-1200:]
            result[name]=dict(test=test,comparison=comparison)
    assert set(result)==set(seeds)
    return result
