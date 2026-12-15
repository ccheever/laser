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

def shared_source(folder=Path('shared')):
    return '\n'.join(body(folder/f) for f in ('coverage.lsrk','lookup.lsrk'))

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
    return placement_core()+'\n'+local_helpers(shared_source())+'\n'+owner

def libraries(run,laser,work,abi):
    code=covered_cells()
    src=work/'cells.lsrk'
    src.write_text(code)
    data=json.loads(run(laser,'build',src,'--owner','GdPlacementCells','--release','--lean',
                        '--emit-abi',abi,'--static-lib',abi/'libcells.a','--json'))
    assert data['owner']=='GdPlacementCells' and data['verification_mode']=='lean4'
    return dict(sha256=digest(code),sites=data['lean_ir'])

def probe(run,laser,work,folder=Path('shared'),wasm=True):
    # Keep the public import graph in the tests. Only the cursor bridge
    # needs the private placement types.
    src=work/'coverage_test.lsrk'
    shutil.copyfile(folder/'coverage.lsrk',work/'coverage.lsrk')
    text=(folder/'coverage_test.lsrk').read_text()+'\n'+placement_core()+'\n'
    text+=(folder/'lookup.lsrk').read_text()+'\n'+(folder/'lookup_test.lsrk').read_text()
    src.write_text(text)
    tests=text.count('pub fn test_gd_')
    data=json.loads(run(laser,'test',src,'--json'))
    assert data['ok'] and data['passed']==tests and tests>0
    assert set(data['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    negative=work/'refusals.lsrk'
    shutil.copyfile(folder/negative.name,negative)
    bad=json.loads(run(laser,'test',negative,'--json',reject=True))
    expected=dict(test_gd_bad_axis='gd_coverage_line',test_gd_empty_reply='gd_coverage_reply')
    assert bad['failed']==len(expected) and bad['passed']==0
    for failure in bad['failures']:
        name=failure['test']
        assert 'precondition failed on `'+expected.pop(name)+'`' in failure['pilot']
        assert all(failure[arm]==name+' 4 0' for arm in ('native-o3','native-asan-ubsan'))
    assert not expected
    if not wasm: return
    module=work/'coverage.wasm'
    src.write_text(text.replace('pub fn test_gd_', '@export_abi\npub fn test_gd_'))
    run(laser,'build',src,'--target=wasm32','--release','--lean','-o',module)
    assert int(run('node','oracle/table.js',module))==tests
    return dict(tests=tests,wasm=tests,arms=data['arms'],sha256=digest(text),
                refusals=bad['failed'],refusal_sha256=digest(negative.read_text()))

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
    return once(text, 'p.coverage[a].as_ref(),', 'p,')

def install(src):
    for name,change in [('lib',driver),('placement',placement),('sizing',sizing)]:
        path=src/(name+'.rs')
        path.write_text(change(path.read_text()))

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

def verify(run,laser,work,abi,rust,flags):
    tests=probe(run,laser,work)
    owner=libraries(run,laser,work,abi)
    checks=cancellation(run,rust,work,abi,flags)
    result=dict(coverage=tests,owner=owner,retirement=checks)
    print('Grid shared checks',result,flush=True)
    return result
