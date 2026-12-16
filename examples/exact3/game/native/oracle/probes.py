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

# Compile an independent result-substitution control for every generated
# entry. In a single executable each named trial runs its own wrapper with
# fresh arguments. A trace by itself would accept the second fault.
def forwarding(work,run):
    source=(work/'overlay/game/gn/lib.rs').read_text()
    tests=[]
    def instrument(m):
        header,name,args,body,result=m.groups()
        values=[]
        for arg in args.split(','):
            argname,ty=map(str.strip,arg.split(':',1))
            if name=='gn_premultiply':
                values.append('&mut pixels')
            elif argname=='s' and name in ('gn_account','gn_command_token','gn_command_finish','gn_turn'):
                values.append('&mut [0;22]')
            elif ty.startswith('&mut ['): values.append('&mut []')
            elif ty.startswith('&mut '): values.append('&mut Default::default()')
            elif ty.startswith('&'): values.append('&[]')
            else: values.append('Default::default()')
        call=f"{name}({','.join(values)}).unwrap()"
        scalar=result=='out_ret'
        if not scalar:
            assert name=='gn_premultiply'
            call='{let mut pixels=[7u8,8,9,255];'+call+';pixels[0]}'
        # The first execution obtains the original binding's answer. The
        # second changes only the K result at the ABI return. The third
        # still calls K but substitutes the first, observationally correct
        # answer. A wrapper consuming the K result must react to the change.
        tests.append('''    {
        let invoke=|| %s;
        set_mode(0);
        let original=invoke();
        set_mode(1);
        let changed=invoke();
        assert_eq!(changed,!original,"did not forward %s");
        set_mode(2);
        let replaced=invoke();
        assert_eq!(replaced,original,"bad control for %s");
        assert_ne!(replaced,changed,"accepted substitution for %s");
        println!("%s");
    }'''%(call,name,name,name,name))
        value='out_ret' if scalar else 'rows[0]'
        marker='    LaserError::from_status(st)?;'
        assert body.count(marker)==1,name
        body=body.replace(marker,marker+f'''
    let baseline={value};
    if crate::mode()!=0 {{ {value}=!{value}; }}''')
        last='return Ok(baseline);' if scalar else 'rows[0]=baseline;'
        return header+body+'    if crate::mode()==2 { '+last+' }\n    Ok('+result+')\n}'
    pattern=r'(?ms)^(pub fn (gn_\w+)\(([^)]*)\) -> Result<[^{}]+> \{)(.*?^)    Ok\((out_ret|\(\))\)\n\}'
    checked,n=re.subn(pattern,instrument,source)
    expected=set(re.findall(r'(?m)^pub fn (gn_\w+)\(',source))
    assert n==len(expected) and expected
    path=work/'forwarding.rs'
    path.write_text(checked+'''
use std::sync::atomic::{AtomicU8,Ordering};
static MODE:AtomicU8=AtomicU8::new(0);
fn mode()->u8{MODE.load(Ordering::SeqCst)}
fn set_mode(n:u8){MODE.store(n,Ordering::SeqCst)}
fn main(){
'''+'\n'.join(tests)+'\n}\n')
    exe=work/'forwarding'
    run('rustc','--edition=2021','-Awarnings',path,'-L',work,'-lstatic=gn','-o',exe)
    lines=run(exe).splitlines()
    assert len(lines)==len(expected) and set(lines)==expected
    print('Post-call substitutions rejected:',len(lines),flush=True)
    return sorted(lines)
