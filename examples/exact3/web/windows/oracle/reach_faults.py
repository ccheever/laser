"""Replace each reach entry with its stock implementation, keeping the answer."""
from pathlib import Path
import os, re
from collections import Counter
from gate import misses

def check(run,work,tree,expected):
    src=tree/'web/src'
    stock=(src/'reach.rs').read_text()
    code=Path('oracle/adapter/reach.rs').read_text()
    code=code.replace('use exact_plan::Plan;',stock[stock.index('use exact_kernel'):stock.index('// The margin')])
    members=stock[stock.index('    fn lengths'):stock.index('    pub(crate) fn start_only')]
    members+=stock[stock.index('    pub(crate) fn expressions'):stock.index('\n}',stock.index('    pub(crate) fn expressions'))]
    code=code.replace('impl EdgeMargin {','impl EdgeMargin {\n'+members)
    entries={}
    for fn in re.findall(r'(?m)^ *(?:pub\(crate\) )?fn (\w+)\(',Path('oracle/adapter/reach.rs').read_text()):
        if fn in ('pack','unpack'):continue
        start=stock.index('fn '+fn+'(')
        indent=stock[stock.rfind('\n',0,start)+1:start]
        indent=indent[:len(indent)-len(indent.lstrip())]
        end=stock.index('\n'+indent+'}',start)
        body=stock[stock.index('{',start)+1:end]
        if fn=='start_only': body='let margin=m;'+body
        if fn=='runtime': body='let window_rows=rows;let measured_end=tail;'+body
        idx=code.index('{',code.index('fn '+fn+'('))+1
        entries[fn]={'admit':'reach_admit','enabled':'reach_enabled','runtime':'reach'}.get(fn,'margin_'+fn)
        code=code[:idx]+f'\nif std::env::var("STOCK_ENTRY").as_deref()==Ok("{fn}") {{return (|| {{'+body+'\n})();}\n'+code[idx:]
    assert len(entries)==8,entries
    (work/'stock_entry.rs').write_text(code)
    driver=Path('oracle/admission.rs').read_text().replace('adapter/reach.rs','stock_entry.rs')
    driver=driver.replace('if usize::BITS == 64 {','if false {')
    driver=driver.replace('use adapter::EdgeMargin as M;', '''use adapter::EdgeMargin as M;
    assert!(!adapter::runtime(true, false, true, (true,false), true, true, Some(M::default())).is_empty());''')
    prefix=(work/'reference.rs').read_text().split('mod reach {')[0]
    (work/'entry_check.rs').write_text(driver+'\n'+prefix)
    # Use the same Cargo library identities as the successful plan test.
    args=['cargo','build','--offline','--locked','--manifest-path',tree/'Cargo.toml',
          '-p','exact-plan','-p','exact-kernel-style','--message-format=json']
    import json
    libraries=[Path(f) for row in map(json.loads,run(*args).splitlines()) for f in row.get('filenames',[])
               if f.endswith(('.rlib','.so','.dylib'))]
    deps=['--extern=windows_k='+str(work/'libwindows_k.rlib')]
    for name in ('exact_plan','exact_kernel_style'):
        deps.append('--extern='+name+'='+str(next(p for p in libraries if p.name=='lib'+name+'.rlib' or p.name.startswith('lib'+name+'-'))))
    exe=work/'entry_check'
    run('rustc','--edition=2021','-O',work/'entry_check.rs','-L',work,
        *['-Ldependency='+str(d) for d in sorted({p.parent for p in libraries})],
        *deps,'-o',exe,env=dict(os.environ,ADMIT_REF=str(work/'admit_ref.rs')))
    trace=work/'entry.trace'
    refused=[]
    for name in ['']+list(entries):
        trace.write_text('')
        result=run(exe,env=dict(os.environ,WINDOWS_TRACE=str(trace),STOCK_ENTRY=name))
        assert result==expected
        calls=Counter(row.split('\t')[-1] for row in trace.read_text().splitlines())
        absent=misses(calls,set(entries.values()))
        assert absent==([entries[name]] if name else []),(name,absent,calls)
        if name: refused.append(name)
    return refused
