"""Negative control using the same generated functions as the Cargo overlay."""
from pathlib import Path
import csv
import os
import re

def required():
    return {entry for row in csv.DictReader(Path('oracle/scope.tsv').open(),delimiter='\t')
            for entry in row['required_native_calls'].split()}

def missing(entries):
    return required()-set(entries)

def bypass(work,run):
    source=(work/'overlay/game/gn/lib.rs').read_text()
    calls=[]
    def change(m):
        name,args=m.groups()
        values=[]
        for arg in args.split(','):
            if not arg.strip(): continue
            ty=arg.split(':',1)[1].strip()
            values.append('&mut []' if ty.startswith('&mut [') else '&mut Default::default()' if ty.startswith('&mut ') else '&[]' if ty.startswith('&') else 'Default::default()')
        calls.append((name,','.join(values)))
        return m[0]+'\n    return Ok(Default::default());\n'
    broken=re.sub(r'(?m)^pub fn (gn_\w+)\(([^)]*)\) -> Result<[^{}]+> \{',change,source)
    assert calls and not missing(name for name,_ in calls)
    path=work/'bypass.rs'
    path.write_text(broken+'\nfn main(){\n'+''.join(f'let _={name}({args}).unwrap();\n' for name,args in calls)
                    +'println!("{}");\n}}\n'.format(len(calls)))
    run('rustc','--edition=2021','-Awarnings',path,'-L',work,'-lstatic=gn','-o',work/'bypass')
    trace=work/'skipped'
    trace.mkdir()
    before=os.environ.get('GN_TRACE')
    try:
        os.environ['GN_TRACE']=str(trace)
        count=int(run(work/'bypass'))
    finally:
        if before is None: del os.environ['GN_TRACE']
        else: os.environ['GN_TRACE']=before
    assert count==len(calls)
    observed={p.name for p in trace.glob('gn_*')}
    assert not observed and missing(observed)==required()
    print('Early returns rejected:',count,'wrappers,',len(required()),'required calls absent',flush=True)
    return dict(wrappers=count,missing=sorted(missing(observed)),observed=sorted(observed))
