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
    ('G3PlayingSlots(active: 0, scopes: 0, words: 0)','G3PlayingSlots(active: 1, scopes: 0, words: 0)'),
    ('if n>rows.len/stride: return 0xffffffff','if n>=rows.len/stride: return 0xffffffff'),
    ('if rows[i*stride]<key','if rows[i*stride]<=key'),
    ('at<state.active and rows[at]==key','at<state.active and rows[at]!=key'),
    ('next.status!=0 or next.completed','next.status==0 or next.completed'),
    ('next.completed>as_u64(capacity)','next.completed>=as_u64(capacity)'),
    ('next.remaining>as_u64(words/2)','next.remaining>=as_u64(words/2)'),
    ('updated.active=as_u32(next.completed)','updated.active=as_u32(next.remaining)'),
    ('updated.scopes=as_u32(next.remaining)','updated.scopes=as_u32(next.completed)'),
    ('updated.words=updated.scopes*2','updated.words=updated.scopes*1'),
    ('socket_candidates: 0, socket_pending: 0, socket_visited: 0','socket_candidates: 1, socket_pending: 0, socket_visited: 0'),
    ('if fresh:\n\t\tbook.hosts','if not fresh:\n\t\tbook.hosts'),
    ('book.counts=empty.counts','book.counts=book.counts'),
    ('c.composed=c.composed+first','c.composed=c.composed+second'),
    ('c.nodes=c.nodes+second','c.nodes=c.nodes+first'),
    ('c.written=c.written+first','c.written=c.written+second'),
    ('c.bytes=c.bytes+second','c.bytes=c.bytes+first'),
    ('c.socket_candidates+first','c.socket_candidates+second'),
    ('c.socket_visited+first','c.socket_visited+second'),
    ('c.socket_resolved+first','c.socket_resolved+second'),
    ('c.socket_composed+second','c.socket_composed+first'),
    ('c.socket_written+first','c.socket_written+second'),
    ('c.socket_pending=as_u64(pending)','c.socket_pending=as_u64(hosts)'),
    ('book.moving=moving','book.moving=hosts'),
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
    'g3_playing_new':'G3PlayingSlots {active:1,..Default::default()}',
    'g3_playing_find':'false',
    'g3_playing_publish':'true',
    'g3_motion_note':'true',
    'g3_motion_clear':'true',
    'g3_motion_retained':'true',
    'g3_model_work_new': 'G3ModelWork { batches: 1, visits: 0 }',
    'g3_model_work_note': 'true',
    'g3_model_work_publish': 'true',
}
cases=[
    ('socket_work::one_host_discovers_each_child_once_while_playing_and_moving',
     'children=', ['g3_playing_find','g3_playing_publish']),
    ('socket_work::one_host_discovers_each_child_once_while_playing_and_moving',
     'active slot prefix', ['g3_playing_new']),
    ('socket_work::a_small_unrelated_population_adds_no_socket_work',
     'assertion `left == right` failed',['g3_motion_clear','g3_motion_note']),
    ('socket_work::only_named_hosts_are_retained',
     'assertion `left == right` failed',['g3_motion_retained']),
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

def audit():
    """Check non-additive coverage against original per-file physical lengths."""
    import csv
    def rows(path,sep):
        with path.open() as f:
            return list(csv.DictReader(f,delimiter=sep))
    inventory={r['rust_path']:int(r['rust_lines']) for r in rows(root/'inventory.csv',',')}
    table=rows(root/'SEAMS.tsv','\t')
    assert [r['seam'] for r in table]==[p.stem for p in modules()]
    assert list(table[0])==['seam','kind','rows waiting','lines waiting','state']
    by_name={}
    union=set()
    for r in table:
        files=r['rows waiting'].split(',')
        assert len(files)==len(set(files)) and all(f.startswith('game/3d/src/') for f in files)
        assert r['kind'] in ('storage','payload','map','object','callback')
        assert r['state'] in ('open','published','adopted')
        lines=sum(inventory[f] for f in files)
        assert lines==int(r['lines waiting'])
        by_name[r['seam']]=lines
        union.update(files)
    assert list(by_name.values())==sorted(by_name.values(),reverse=True)
    return dict(lines_by_seam=by_name,distinct_files=len(union),
                distinct_lines=sum(inventory[f] for f in union))
