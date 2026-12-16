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
    program=Path('oracle/compare.rs').read_text()+Path('oracle/float.rs').read_text()+Path('oracle/adapter/zero.rs').read_text()
    plan=(rust/'plan/src/lib.rs').read_text()
    program=program.replace('// HAPTICS',item(plan,'pub const HAPTIC_KINDS:','];'))
    start=data.index('let mut end = by_ms.map_or(')
    stop=data.index('#[cfg(not(exact_core_no_std))]',start)
    program=program.replace('// RUST_DEADLINE',data[start:stop])
    for key,body in rust_items.items():
        assert program.count(key)==1
        program=program.replace(key,body)
    (tmp/'compare.rs').write_text(program)
    run('rustc','--edition=2021','-O','compare.rs','-L','.','-lstatic=data','-o','compare')
    report['generated']=json.loads(run('./compare'))
    assert min(report['generated'][k] for k in ('headers','messages','haptics','keys'))>=1000000
    assert report['generated']['clock_inputs']>=5832 and report['generated']['visits']>=812
    assert report['generated']['invalid_utf8']>0
    page=(rust/'plan/src/page.rs').read_text()
    page=page[page.index('#[derive',page.index('/// What the host last said')):]
    page=page[:page.index('\n    }',page.index('pub fn from_bits('))+6]+'\n}'
    facts=Path('oracle/adapter/facts.rs').read_text()
    code=Path('oracle/pages.rs').read_text().replace('// PAGE',page)
    code=code.replace('// ORIGINAL',data[data.index('    pub fn set_window_focus(&mut self, focused:'):data.index('    /// Transactionally update host-owned facts')])
    code=code.replace('// INSTALLED',facts[:facts.index('    pub fn update_host_facts')])
    code=code.replace('// COMPLETION',facts[facts.index('fn ce_completion'):])
    (tmp/'pages.rs').write_text(code)
    run('rustc','--edition=2021','-O','pages.rs','-L','.','-lstatic=data','-o','pages')
    report['generated']['page_updates']=int(run('./pages'))
    assert report['generated']['page_updates']==65536*5*3
    sparse(tmp,run,report)
    metrics(data,tmp,run,report)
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

def sparse(tmp,run,report):
    mock=Path('oracle/samples.rs').read_text().split('#[cfg(not(bench))]')[0]
    mock=mock.replace('Cancelled,','Cancelled = 14,')
    start=mock.index('pub struct CoreEngine')
    ctor=mock.index('fn engine<')
    engine=mock[start:mock.index('#[path')]+mock[ctor:]
    engine=engine.replace('BTreeMap<usize, (u64, u64)>','Vec<[u64;67]>').replace('BTreeMap::new()', 'Vec::new()')
    for item in ('fn engine<','module_samples:', 'session:', 'view:'):
        engine=engine.replace('    '+item,'    pub(super) '+item,1) if item!='fn engine<' else engine.replace(item,'pub(super) '+item)
    program=mock+Path('oracle/sparse.rs').read_text().replace('// ENGINE',engine)
    (tmp/'sparse.rs').write_text(program)
    adapter=Path('oracle/adapter/subscriptions.rs').read_text()
    assert adapter.count('let code = ce_publish_module_value(')==1
    adapter=adapter.replace('let mut completion = 0;', 'let mut completion = 0; let mut calls=0;')
    adapter=adapter.replace('let code = ce_publish_module_value(', """
        calls+=1;
        assert!(calls<=61);
        crate::PEAK.with(|m|m.set(m.get().max(calls)));
        let code = ce_publish_module_value(""")
    (tmp/'adapter.rs').write_text(adapter)
    run('rustc','--edition=2021','-O','sparse.rs','-L','.','-lstatic=data','-o','sparse')
    report['sparse']=json.loads(run('./sparse'))

def metrics(data,tmp,run,report):
    first=data.index('let extra = if self.calls.keep_finished')
    stock=data[first:data.index('\n        }',first)]
    body=Path('oracle/metrics.rs').read_text().replace('// STOCK',stock)
    (tmp/'metrics.rs').write_text(body.replace('// ADAPTER',Path('oracle/adapter/metrics.rs').read_text()))
    outcomes=report['overflow']={}
    for checks,debug in [('yes','no'),('no','yes')]:
        run('rustc','--edition=2021','-O','-C','overflow-checks='+checks,'-C','debug-assertions='+debug,
            'metrics.rs','-L','.','-lstatic=data','-o','metrics')
        row=json.loads(run('./metrics'))
        assert row['inputs'] and (row['panics']>0)==(checks=='yes')
        outcomes['overflow-checks='+checks+' debug-assertions='+debug]=row
