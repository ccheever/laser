import shutil


def stage(root,work,oracle):
    src=(root/'cli/src/ops/dev/watch.rs').read_text()
    (work/'orig_watch.rs').write_text(src[src.index('use std::{'):src.index('#[cfg(test)]')])
    bodies=src[src.index('    fn seeded_macos'):src.index('    #[test]\n    fn discovered_imports')]
    bodies+=src[src.index('    fn unavailable_inputs'):src.rindex('\n}\n\n#[cfg(test)]')]
    (work/'watch_tests.rs').write_text(bodies+'''
pub fn embedded(){
    seeded_macos_dev_watch_tracks_only_reachable_package_inputs();
    unavailable_inputs_remain_watched_until_each_target_retires_them();
}
''')
    shutil.copy(oracle/'watch_cases.rs',work)
    shutil.copy(oracle/'adapter/watch.rs',work/'ad_watch.rs')


def compare(run,w,oracle):
    stage(run.tree,w,oracle)
    run.link(w/'watch_cases.rs','watch_cases','-L','.','-lstatic=manual',crates=['contract','exact_macos','tempfile','serde','exact_location','exact_apple_tool'])
    assert run.run(w/'watch_cases')==(oracle/'watch.jsonl').read_text()
    return dict(embedded=2,sequences=18,steps=247,spellings=9)


def replay(oracle):
    from replay import lit
    import json
    tests=(oracle/'watch_tests.lsrk').read_text()
    for i,(steps,expected) in enumerate(map(json.loads,(oracle/'watch.jsonl').read_text().splitlines())):
        assert len(steps)==len(expected)
        raw=[v for row,r in zip(steps,expected) for v in row+[r]]
        tests+=f'pub fn test_xcli_watch_seq{i}() -> bool:\n\treturn xdw_run(seq: {lit(raw)})\n'
    for i,(key,keep) in enumerate([('app',True),('target',False),('node_modules',False),('.parts',False),(b'\xff',False),('',False),('Target',True),('target2',True),('✓',True)]):
        tests+=f'pub fn test_xcli_watch_entry{i}() -> bool:\n\treturn xdw_visit(name: {lit(key)})=={str(keep).lower()}\n'
    tests+='pub fn test_xcli_watch_order() -> bool:\n\treturn xdw_ordered()\n'
    tests+='pub fn test_xcli_watch_spell() -> bool:\n\treturn xdw_spell(n: 9)\n'
    tests+='pub fn test_xcli_watch_shorter() -> bool:\n\treturn xdw_spell(n: 8)\n'
    # A negative request follows a failed host observation.
    # A pair supplies the directory event kind and expected request.
    for i,(task,n,armed,ops) in enumerate([
        (0,0,0,[1,-3,18,4,-9,11,12,-16,19]),
        (0,0,0,[1,2,18,4,5,5,(1,6),(2,4),-5,(2,8),9,11,12,-16,19]),
        (1,0,0,[14,15,15,-19]),
        (2,2,1,[18,4,-9,11,12,-13,13,19]),
        (2,2,1,[18,4,-9,11,12,-13,-14,15,-16,17,18,4,-9,11,12,-13,13,19]),
        (3,2,1,[18,4,-9,11,12,-14,15,15,-16,17,18,4,-9,11,12,-13,13,19]),
    ]):
        words=[]
        for op in ops:
            kind,request=op if isinstance(op,tuple) else (0,op)
            ok=request>0
            code=abs(request)
            words.extend([kind,ok,code])
        tests+=f'pub fn test_xcli_watch_ops{i}() -> bool:\n\treturn xdw_ops(task: {task},count: 0,native: {n},watching: {str(bool(armed)).lower()},events: {lit(words)})\n'
    return tests


def mutations(run,batch,body,tests):
    seeds=[
        ('file change','if not ok: frame[1]=1\n\t\tif op==9','if ok: frame[1]=1\n\t\tif op==9','seq0'),
        ('surface','if not xdw_match(rows: seen','if xdw_match(rows: seen','seq2'),
        ('directory','if seen[6]!=locale','if seen[6]==locale','seq2'),
        ('save during build','op==3 or op==17','op==3 or op==39','seq0'),
        ('ignored package','b"node_modules"','b"node_modules2"','entry2'),
        ('bad filename','==as_u64(name.len)','!=as_u64(name.len)','entry4'),
        ('manual','if task==3: frame[1]','if task==2: frame[1]','ops5'),
        ('fallback','if ok: next=2','if not ok: next=2','ops0'),
        ('refresh','if seen[0]!=0: next=14','if seen[0]==0: next=14','ops4'),
        ('capture','if update:', 'if not update:','order'),
        ('stamp','if j==2: return meta[2]','if j==2: return meta[1]','order'),
        ('child order','if cli_publish_before','if not cli_publish_before','order'),
        ('target','if complete:', 'if not complete:','seq1'),
        ('retirement','if (src[p+2]&3)!=0','if (src[p+2]&1)!=0','seq1'),
        ('missing','(rows[p]&4)!=0','(rows[p]&4)==0','seq1'),
        ('walked','return i==as_u32(rows[0]) or not','return i==as_u32(rows[0]) or','seq0'),
        ('prefer web','(rows[p+2]&3)==2','(rows[p+2]&3)!=2','spell'),
        ('preserve','if has and target!=0','if has and target==0','spell'),
        ('release spelling','rows[p-3+target]=as_u64(as_u32(rows[p-3+target]))','rows[p-3+target]=rows[p-3+target]','spell'),
        ('budget','required>as_u64(names.len): return -2','required>as_u64(names.len): return -3','shorter'),
        ('dot','end!=a+1','end!=a+2','seq1'),
    ]
    return batch.refuse(run,body,tests,['watch_store','watch'],[(a,b,c,'watch_'+d) for a,b,c,d in seeds],3,'dev')
