"""Build the shared grid interfaces in scratch, leaving group publications intact."""
import hashlib
import json
import os
import re
import shutil
from pathlib import Path

from groups import local_helpers, sources

def digest(text):
    return hashlib.sha256(text.encode()).hexdigest()

def once(text, old, new):
    assert text.count(old)==1, old
    return text.replace(old,new)

def between(text, begin, end, new):
    start=text.index(begin)
    return text[:start]+new+text[text.index(end,start):]

def body(path):
    return re.sub(r'(?m)^from "[^"]+" import [^\n]+$', '', path.read_text())

def placement_core():
    files=[Path('shared.lsrk'), *sources([Path('place')])]
    return local_helpers('\n'.join(p.read_text() for p in files))

def coverage_source(folder=Path('shared')):
    return '\n'.join(body(folder/f) for f in ('coverage.lsrk','lookup.lsrk'))

api=Path('vendor/layout/api')

def walk_parts(folder=Path('shared')):
    return '\n'.join(body(f) for f in (api/'tree/children.lsrk',api/'tree/scan.lsrk',folder/'walk.lsrk'))

def walk_source(folder=Path('shared')):
    return body(api/'shared.lsrk')+'\n'+walk_parts(folder)

def shared_source():
    return coverage_source()+'\n'+walk_parts()+'\n'+body(Path('shared/baseline.lsrk'))

def baseline_source(folder=Path('shared')):
    return local_helpers(body(folder/'baseline.lsrk'))+'\n'+body(folder/'baseline_owner.lsrk')

def baseline_library(run,laser,work,abi,folder=Path('shared')):
    src=work/'baselines.lsrk'
    src.write_text(baseline_source(folder))
    data=json.loads(run(laser,'build',src,'--owner','GdBaselineMap','--release','--lean',
                        '--emit-abi',abi,'--static-lib',abi/'libbaselines.a','--json'))
    assert data['owner']=='GdBaselineMap' and data['verification_mode']=='lean4'
    return dict(sha256=digest(src.read_text()),sites=data['lean_ir'])

def baseline_tests(run,laser,work,folder=Path('shared'),wasm=True):
    shutil.copyfile(folder/'baseline.lsrk',work/'baseline.lsrk')
    expected=dict(test_gd_bad_write='gd_baseline_store',test_gd_bad_read='gd_baseline_find',
                  test_gd_bad_loan='gd_baseline_find')
    return test_module(run,laser,work,'baseline',(folder/'baseline_test.lsrk').read_text(),
                       (folder/'baseline_refusals.lsrk').read_text(),expected,wasm)

def baseline_compare(run,work,abi,mutant=False):
    path=work/'maps'
    path.mkdir()
    exe=path/'test'
    src=path/'main.rs'
    shutil.copyfile('oracle/baseline_probe.rs',src)
    shutil.copyfile(abi/'baselines.rs',path/'baselines.rs')
    adapter=Path('oracle/adapter/distances.rs').read_text()
    def check(bridge,negative):
        (path/'distances.rs').write_text(bridge)
        run('rustc','--edition=2021','-Cpanic=abort',src,'-Lnative='+str(abi),
            '-lstatic=baselines','-o',exe)
        return run(exe,reject=negative)
    assert check(adapter,False).strip()=='baseline replies 16416'
    if mutant: return
    read='s.lookup(0, *key as u64, &mut dst).unwrap()'
    write='s.insert(0, key as u64, value).unwrap()'
    for call,answer in [(write,'true'),(read,'1u32'),('Some(dst[0])','Some(0)')]:
        failure=check(once(adapter,call,answer),True)
        assert 'baseline mismatch' in failure, failure[-300:]
    return dict(maps=4,replies=16416,skipped_store_refused=True,
                skipped_lookup_refused=True,zero_answer_refused=True)

def owner_mutation(run,laser,work,folder,wasm):
    abi=work/'abi'
    abi.mkdir()
    baseline_library(run,laser,work,abi,folder)
    baseline_compare(run,work,abi,mutant=True)

def covered_cells():
    # In this assembly the sizing borrower never takes the key lists.
    # Keep their original retirement counts even after publication.
    owner=Path('place/owner.lsrk').read_text()
    owner=once(owner,'\t\tif ready:\n\t\t\tinline_keys=0\n\t\t\tblock_keys=0\n','')
    owner=once(owner,'s.coverage=coverage','s.coverage=gd_coverage_mask(coverage)')
    owner=between(owner,'\tfn delta(', '\tfn set(', '''\tfn coverage(axis: u32,line: i64,edit dst: Slice[i64]) -> u32:
\t\tfacets fuel
\t\tif not ready or retired or failed or axis>1: return 0
\t\tlet key=gd_coverage_line(axis:,line:)
\t\treturn gd_coverage_find(table:,values:,key:,edit dst:)

''')
    return placement_core()+'\n'+local_helpers(coverage_source())+'\n'+owner

def libraries(run,laser,work,abi):
    code=covered_cells()
    src=work/'cells.lsrk'
    src.write_text(code)
    data=json.loads(run(laser,'build',src,'--owner','GdPlacementCells','--release','--lean',
                        '--emit-abi',abi,'--static-lib',abi/'libcells.a','--json'))
    assert data['owner']=='GdPlacementCells' and data['verification_mode']=='lean4'
    src=work/'walk.lsrk'
    src.write_text(walk_source())
    walk=json.loads(run(laser,'build',src,'--release','--lean','--emit-abi',abi,
                        '--static-lib',abi/'libwalk.a','--json'))
    assert walk['ok'] and walk['verification_mode']=='lean4'
    return dict(sha256=digest(code),sites=data['lean_ir'],
                baselines=baseline_library(run,laser,work,abi),
                walk=dict(sha256=digest(src.read_text()),approved=walk['lean_approved'],total=walk['lean_total']))

def probe(run,laser,work,folder=Path('shared'),wasm=True):
    # Keep the public import graph in the tests. Only the cursor bridge
    # needs the private placement types.
    shutil.copyfile(folder/'coverage.lsrk',work/'coverage.lsrk')
    text=(folder/'coverage_test.lsrk').read_text()+'\n'+placement_core()+'\n'
    text+=(folder/'lookup.lsrk').read_text()+'\n'+(folder/'lookup_test.lsrk').read_text()
    expected=dict(test_gd_bad_axis='gd_coverage_line',test_gd_empty_reply='gd_coverage_reply')
    return test_module(run,laser,work,'coverage',text,(folder/'refusals.lsrk').read_text(),expected,wasm)

def walk_tests(run,laser,work,folder=Path('shared'),wasm=True):
    prefix=walk_source(folder).replace('@export_abi\n','')+'\n'
    text=prefix+(folder/'walk_test.lsrk').read_text()
    negative=prefix+(folder/'walk_refusal.lsrk').read_text()
    return test_module(run,laser,work,'walk',text,negative,dict(test_gd_bad_walk='gd_child_walk'),wasm)

def test_module(run,laser,work,name,text,negative,expected,wasm):
    src=work/(name+'_test.lsrk')
    src.write_text(text)
    tests=text.count('pub fn test_gd_')
    data=json.loads(run(laser,'test',src,'--json'))
    assert data['ok'] and data['passed']==tests and tests>0
    assert set(data['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    refusal=work/(name+'_refusals.lsrk')
    refusal.write_text(negative)
    bad=json.loads(run(laser,'test',refusal,'--json',reject=True))
    assert bad['failed']==len(expected) and bad['passed']==0
    for failure in bad['failures']:
        test=failure['test']
        assert 'precondition failed on `'+expected.pop(test)+'`' in failure['pilot']
        assert all(failure[arm]==test+' 4 0' for arm in ('native-o3','native-asan-ubsan'))
    assert not expected
    if not wasm: return
    module=work/(name+'.wasm')
    src.write_text(text.replace('pub fn test_gd_', '@export_abi\npub fn test_gd_'))
    run(laser,'build',src,'--target=wasm32','--release','--lean','-o',module)
    assert int(run('node','oracle/table.js',module))==tests
    return dict(tests=tests,wasm=tests,arms=data['arms'],sha256=digest(text),
                refusals=bad['failed'],refusal_sha256=digest(negative))

def placement(text):
    text=once(text, 'use alloc::collections::BTreeMap;\n', '')
    text=once(text, 'pub coverage: [Option<BTreeMap<i64, i64>>; 2],', 'pub repeat_flags: u32,')
    text=once(text, 'coverage: Default::default(),', 'repeat_flags: 0,')
    text=once(text, '''        for map in self.coverage.iter_mut().filter_map(Option::take) {
            arena.retire_values(map);
        }
''', '')
    text=between(text, '        let coverage =\n', '        let session = self.occupied.session', '')
    text=once(text, 'advance(0, &data, coverage,', 'advance(0, &data, self.repeat_flags,')
    text=between(text, '            for index in 0..dst[7]', '        }\n        Ok(true)', '')
    return text+'\n'+Path('oracle/adapter/coverage.rs').read_text()

def sizing(text):
    text=once(text, 'use alloc::collections::BTreeMap;\n', '')
    text=once(text, 'coverage: Option<&BTreeMap<i64, i64>>,', 'coverage: &crate::placement::Placement,')
    return between(text, '            delta = coverage\n','            let explicit =',
                   '            delta = coverage.covered_line(axis, line).unwrap_or_default();\n')

def driver(text):
    text=once(text, 'use alloc::collections::BTreeMap;\n', '')
    text=once(text,'p.coverage = [0, 1].map(|a| (flags & (4 << a) != 0).then(BTreeMap::new));',
              'p.repeat_flags = flags;')
    text=once(text,'mod geometry;', 'mod geometry;\nmod walk;')
    text=between(text,'            children_of: match init[9] {','            kind: kind.clone(),',
                 '            children_of: gd_native::walk::ffi::gd_child_walk(init[9]).unwrap(),\n')
    text=between(text, '// The adapter lends contiguous storage','// Each entry is an opaque layout object.',
                 Path('oracle/adapter/distances.rs').read_text()+'\n')
    text=selector(text,1)
    return once(text, 'p.coverage[a].as_ref(),', 'p,')

def selector(text,n):
    fn='children_of: fn(NodeKey) -> BoxChildren'
    assert text.count(fn)==n
    text=text.replace(fn, 'children_of: gd_native::walk::ffi::GdChildWalk')
    return once(text, '(self.children_of)(ctx.node)', 'crate::walk::Walk::start(self.children_of, ctx.node)')

def lanes(text):
    return once(selector(text,2),'walk: Option<BoxChildren>','walk: Option<crate::walk::Walk>')

def install(src):
    for name,change in [('lib',driver),('placement',placement),('sizing',sizing),('lanes',lanes)]:
        path=src/(name+'.rs')
        code=change(path.read_text())
        if name=='placement':
            code='use crate::walk::Walk as BoxChildren;\n'+code
        path.write_text(code)
    shutil.copyfile('oracle/adapter/walk.rs',src/'walk.rs')

def cancellation(run,rust,work,abi,flags):
    # Exercise the actual placement adapter, including the counted release
    # iterator. Compare each published key with the original ordered maps.
    path=work/'coverage'
    path.mkdir()
    lib=path/'lib.rs'
    lib.write_text((abi/'place.rs').read_text()+'\npub mod cells;\n')
    shutil.copyfile(abi/'cells.rs',path/'cells.rs')
    library=path/'libgd_place.rlib'
    run('rustc','--edition=2021','-O','-Cpanic=abort','--crate-name=gd_place','--crate-type=rlib',
        lib,'-Lnative='+str(abi),'-lstatic=place','-lstatic=cells','-o',library,cwd=rust)
    test=Path('place/oracle/stock/retire.rs').read_text()
    test=once(test,'include!("../adapter/placement.rs");',
              placement(Path('place/oracle/adapter/placement.rs').read_text()))
    test=once(test,'include!("../adapter/occupancy.rs");',Path('place/oracle/adapter/occupancy.rs').read_text())
    test=once(test,'k.coverage[axis] = Some(BTreeMap::new());','k.repeat_flags |= 4 << axis;')
    test=once(test,'assert_eq!(r.coverage, k.coverage);','''for axis in 0..2 {
                let map = r.coverage[axis].as_ref();
                for line in r.first[axis]-1..=r.end[axis]+1 {
                    let expected = map.and_then(|m| m.get(&line)).copied();
                    assert_eq!(k.covered_line(axis, line), expected, "coverage mismatch");
                }
            }''')
    src=path/'retire.rs'
    exe=path/'test'
    def check(code,negative):
        src.write_text(code)
        run('rustc',src,*flags,'--extern=gd_place='+str(library),'-o',exe,cwd=rust)
        return run(exe,reject=negative)
    output=check(test,False)
    assert 'total=2924, mismatches=0' in output
    call='session.coverage(0, axis as u32, line, &mut dst).unwrap()'
    for replacement in ('1u32','{ let result = '+call+'; dst[0] = 0; result }'):
        log=check(once(test,call,replacement),True)
        assert 'coverage mismatch' in log, log[-500:]
    return dict(prefixes=2924,skipped_lookup_refused=True,zero_answer_refused=True)

def traversal(run,rust,work,abi,flags):
    path=work/'traversal'
    path.mkdir()
    src=path/'main.rs'
    exe=path/'test'
    shutil.copyfile(abi/'walk.rs',path/'walk.rs')
    code=Path('oracle/walk_probe.rs').read_text()
    adapter=Path('oracle/adapter/walk.rs').read_text()
    def check(main,bridge,negative):
        src.write_text(main)
        (path/'adapter.rs').write_text(bridge)
        run('rustc',src,*flags,'-Lnative='+str(abi),'-lstatic=walk','-o',exe,cwd=rust)
        return run(exe,reject=negative)
    steps=check(code,adapter,False)
    assert steps.splitlines()==['walk 0 36','walk 1 27'],steps
    call='k::gd_child_begin(plan, node.index, node.generation, &mut words).unwrap()'
    skip=check(code,once(adapter,call,'true'),True)
    call='walk::ffi::gd_child_walk(mode).unwrap()'
    wrong='{ let mut tag = '+call+'; tag.mode ^= 1; tag }'
    swap=check(once(code,call,wrong),adapter,True)
    assert 'child reply mismatch' in skip and 'child reply mismatch' in swap
    return dict(principal=36,measured=27,skipped_begin_refused=True,wrong_selector_refused=True)

def inputs():
    files=[*Path('shared').glob('*.lsrk'), *Path('oracle/adapter').glob('*.rs'),
           Path('oracle/seams.py'),Path('oracle/walk_probe.rs'),Path('oracle/baseline_probe.rs')]
    return {str(path):digest(path.read_text()) for path in sorted(files)}

def verify(run,laser,work,abi,rust,flags):
    tests=probe(run,laser,work)
    owner=libraries(run,laser,work,abi)
    checks=cancellation(run,rust,work,abi,flags)
    result=dict(coverage=tests,owner=owner,retirement=checks)
    result['walk']=walk_tests(run,laser,work)
    result['traversal']=traversal(run,rust,work,abi,flags)
    result['baseline']=baseline_tests(run,laser,work)
    result['maps']=baseline_compare(run,work,abi)
    print('Grid shared checks',result,flush=True)
    result['inputs']=inputs()
    return result
