"""Harvest the Rust test cases without modifying the server or CLI library."""
import json,re,shutil
import group_runner as g

w=g.work
modules=['forma_cli','forma_serve']+['forma_serve_'+m for m in ['base','contract','rows','shadow_columns','slots']]

def stage(m):
    source=(g.rust/'contract/cli/tests/it'/(m+'.rs')).read_text()
    names=re.findall(r'^#\[test\]\s*fn (\w+)\(',source,re.M)
    assert len(names)==source.count('#[test]') and names,m
    src=source.replace('#[test]','').replace('../../../../forma/tests/',str(g.rust/'forma/tests')+'/')
    src=src.replace('std::fs::write(', 'crate::write(')
    src=re.sub(r'\.args\((.+)\)$',r'.args(crate::launch(\1))',src,flags=re.M)
    if m=='forma_serve':
        src=src.replace('return (Value::Null, events);','crate::answer(&request,&Value::Null,&events);return (Value::Null, events);')
        src=src.replace('return (v, events);','crate::answer(&request,&v,&events);return (v, events);')
        src=src.replace('let out = child.wait_with_output()', 'crate::observe(json!({"plan":request,"text":text}));let out = child.wait_with_output()')
        src=src.replace('writeln!(s.input.as_mut()', 'crate::observe(json!({"oversize":1<<21,"invalid":[255,254]}));writeln!(s.input.as_mut()')
        assert src.count('crate::answer(')==2
    if m=='forma_serve_base':
        src=src.replace('let refused = exact_forma::check(&src,', 'crate::observe(serde_json::json!({"design":src}));let refused = exact_forma::check(&src,')
    if m=='forma_cli':
        src=src.replace('    (\n        out.status.success(),','    crate::observe(serde_json::json!({"stdout":out.stdout,"stderr":out.stderr,"exit":out.status.code()}));\n    (\n        out.status.success(),')
    src+='\npub fn cases(name:&str){match name{\n'+''.join(f'"{n}"=>{n}(),\n' for n in names)+'_=>unreachable!()}}\n'
    (w/(m+'.rs')).write_text(src)
    return names

def collect():
    names={m:stage(m) for m in modules}
    src=(g.oracle/'observe.rs').read_text()+'\n'+''.join(f'mod {m};\n' for m in modules)
    src+='fn main(){observe(json!({"pid":std::process::id(),"tmp":std::env::temp_dir()}));let argv=std::env::args().collect::<Vec<_>>(); match argv[1].as_str(){\n'
    src+=''.join(f'"{m}"=>{m}::cases(&argv[2]),\n' for m in modules)+'_=>unreachable!()}}\n'
    (w/'observe.rs').write_text(src)
    g.run(2,'cargo',['cargo','build','--offline','--locked','--release','-p','contract','--lib','--bin','contract','--message-format=json'],g.rust)
    binary=next(t['executable'] for t in (json.loads(l) for l in (w/'cargo.log').read_text().splitlines() if l.startswith('{')) if t.get('executable') and t['target']['name']=='contract')
    for m in modules:
        p=w/(m+'.rs')
        p.write_text(p.read_text().replace('env!("CARGO_BIN_EXE_contract")',json.dumps(binary)))
    g.rustc('observe','observer',deps=('contract_lower','exact_forma','exact_kernel_style','serde_json','sha2'))
    rows=[]
    for m in names:
        for i,n in enumerate(names[m]):
            (w/'seen.jsonl').write_text('')
            test=m+'_'+str(i)
            g.run(2,test,['./observer',m,n],exits=(0,101,-6))
            step=g.evidence['rungs']['2'][-1]
            step.update(case=n)
            dest=w/(test+'.jsonl')
            shutil.copyfile(w/'seen.jsonl',dest)
            seen=[json.loads(l) for l in dest.read_text().splitlines()]
            rows.append((m,n,test,step['exit'],len(seen)-1))
    (w/'observed.json').write_text(json.dumps(rows,indent=2))
    print(len(rows),'cases, exceptions', [r for r in rows if r[3] or not r[4]])
    assert all(r[3]==0 and r[4]>0 for r in rows)
    return rows
