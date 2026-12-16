"""Use the pinned Rust bodies verbatim with deterministic session inputs."""
from pathlib import Path
import json

def compare(tmp,rust,run,report):
    root=rust/'engine'
    data=(root/'core-engine/src/data.rs').read_text()
    kept=(root/'core-data/src/kept.rs').read_text()
    session=(root/'core-plan/src/state/data.rs').read_text()
    timers=(root/'core-plan/src/state/timers.rs').read_text()
    def item(s,start,stop='\n}'):
        i=s.index(start)
        return s[i:s.index(stop,i)+len(stop)]
    rust_items={'// VALIDATOR':item(kept,'pub const KEPT_VALIDATOR_BYTES:', ';')+'\n'+
                '\n'.join(item(kept,'pub fn '+f+'(') for f in ('valid_validator','extract_validators','says_no_store','says_vary_star','forbids_keep')),
                '// CONDITION':item(data,'let has_cond = issued.work.request.headers.iter().any','});'),
                '// VISIT':item(session,'pub fn visit_due_bounded(', '\n    }'),
                '// BOUND':item(timers,'pub(super) const FIRE_LIMIT:', ';'),
                '// TRANSFER':item(data,'pub fn take_surface_messages(', '\n    }')+'\n'+item(data,'pub fn pop_surface_message(', '\n    }')}
    program=Path('oracle/compare.rs').read_text()+Path('oracle/float.rs').read_text()
    start=data.index('let mut end = by_ms.map_or(')
    stop=data.index('#[cfg(not(exact_core_no_std))]',start)
    program=program.replace('// RUST_DEADLINE',data[start:stop])
    for key,body in rust_items.items():
        assert program.count(key)==1
        program=program.replace(key,body)
    (tmp/'compare.rs').write_text(program)
    run('rustc','--edition=2021','-O','compare.rs','-L','.','-lstatic=data','-o','compare')
    report['generated']=json.loads(run('./compare'))
    assert min(report['generated'][k] for k in ('headers','messages'))>=1000000
    assert report['generated']['clock_inputs']>=1000 and report['generated']['visits']>=812
    assert report['generated']['invalid_utf8']>0
    state=(root/'core-engine/src/state.rs').read_text()
    program=Path('oracle/seams.rs').read_text()
    for tag,source,method in [('NEXT_INDEX',state,'pub(super) fn next_index('),
                              ('SINCE',state,'pub(super) fn since('),
                              ('HOST_UPDATE',data,'pub fn update_host_facts(')]:
        program=program.replace('// '+tag,item(source,method,'\n    }'))
    (tmp/'seams.rs').write_text(program)
    run('rustc','--edition=2021','-O','seams.rs','-L','.','-lstatic=data','-o','seams')
    report['generated'].update(json.loads(run('./seams')))
    for name in ('conditional','turns','host_updates'):
        assert report['generated'][name]>0
