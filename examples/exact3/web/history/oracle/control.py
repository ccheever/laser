"""R9. Replay each ABI through the linked adapter, then skip one call site."""
import os, re, subprocess
from pathlib import Path

def control(work,run,source):
    entries=sorted(re.findall(r'@export_abi\s+pub fn web_(\w+)',source))
    dispatch=work/'dispatch.rs'
    dispatch.write_text('fn writer(name:&str)->Writer{match name{\n'+
        ''.join(f'"{name}"=>ffi::web_{name},\n' for name in entries)+'_=>panic!()}}')
    forward=Path('oracle/adapter/forward.rs').read_text()
    fault=work/'early.rs'
    # Seed every forwarding loop: the whole-buffer writer by entry name,
    # the part-wise writers and the code_replace scanner by loop name.
    seeds=[('let mut buf=','if std::env::args().nth(1).as_deref()==Some(name){return Ok(vec![])} '),
           ('let mut draft=','if std::env::args().nth(1).as_deref()==Some("forward_parts"){return vec![]} '),
           ('let mut response=[0;8];','if std::env::args().nth(1).as_deref()==Some("forward_ranges"){return} ')]
    for key,seed in seeds:
        assert forward.count(key)==1,key
        forward=forward.replace(key,seed+key)
    fault.write_text(forward)
    entries=sorted(entries+['forward_parts','forward_ranges'])
    exe=work/'control'
    run('rustc','--edition=2021','-O','oracle/control.rs','-L',work,'-lstatic=history','-o',exe,
        env=dict(os.environ,FORWARD=str(fault),DISPATCH=str(dispatch)))
    env=dict(os.environ)
    env.pop('HISTORY_CALLS',None)
    assert run(exe,env=env).splitlines()==entries
    refused=[]
    for name in entries:
        p=subprocess.run([exe,name],capture_output=True,text=True,env=env)
        assert p.returncode==42 and p.stderr.strip()=='different answer for '+name,(name,p.returncode,p.stderr)
        refused.append(name)
    return dict(refused=len(refused),entries=refused)

def generated(work,run):
    env=dict(os.environ,BINDINGS=str(work/'history.rs'))
    for var,file,name in [('SELECT','routes','select_template'),('WIRE','route_kept','wire'),('HREF','sanitize','wrap_fragment_href'),('EVENT','events','replace_once'),('TOKEN','route_instances','code_replace')]:
        raw=(Path(env['RUST_TREE'])/'web/src'/(file+'.rs')).read_text()
        a=raw.rindex('\n',0,raw.index('fn '+name+'('))+1
        dest=work/(var.lower()+'.rs')
        dest.write_text(raw[a:raw.index('\n}',a)+2])
        env[var]=str(dest)
    run('rustc','--edition=2021','-O','oracle/generated.rs','-L',work,'-lstatic=history','-o',work/'generated',env=env)
    import json
    r=json.loads(run(work/'generated'))
    r['entries']=['persist_init','persist_commit','fragment_href','route_instances','split_stack','kept_wire','instance_edit','kept_session']
    r['part_cases']=dict(total=r['per_entry'],valid_per_writer=r['per_entry']-r['invalid_scripts'],writers=['persist_commit','persist_init','fragment_href','code_replace','kept_wire','instance_edit'])
    assert r['per_entry']>=1000000
    print(r,flush=True)
    return r

def shapes(work,run):
    import json
    # Use cargo's actual filenames. No assumptions about deps/ or hashes.
    artifacts=(work/'probe-artifacts.jsonl').read_text()
    libs={}
    search=set()
    for row in map(json.loads,artifacts.splitlines()):
        if row['reason']!='compiler-artifact':continue
        search.update(str(Path(f).parent) for f in row['filenames'])
        name=row['target']['name']
        if name in ('serde','serde_json'):
            for f in row['filenames']:
                if f.endswith('.rlib'):libs[name]=Path(f)
    raw=(Path(os.environ['RUST_TREE'])/'web/src/web_settings.rs').read_text()
    (work/'types.rs').write_text(raw[raw.index('#[derive'):raw.index('impl Settings')].replace('pub(super)','pub(crate)'))
    view=Path('oracle/adapter/input.rs').read_text()
    (work/'view.rs').write_text(view[:view.index('    pub fn code(')]+'}\n')
    args=['rustc','--edition=2021','-O','oracle/shape_generated.rs','-L',work,'-lstatic=history','-o',work/'shapes']
    for name in ['serde','serde_json']:
        args.extend(['--extern',name+'='+str(libs[name]),'-L','dependency='+str(libs[name].parent)])
    (work/'search.txt').write_text(''.join('-Ldependency='+p+'\n' for p in sorted(search)))
    args.append('@'+str(work/'search.txt'))
    run(*args,env=dict(os.environ,TYPES=str(work/'types.rs'),VIEW=str(work/'view.rs'),BINDINGS=str(work/'history.rs')))
    r=json.loads(run(work/'shapes'))
    assert r['per_entry']>=1000000
    print(r,flush=True)
    return r

def boundaries(work,root):
    # Use rustc -O for the release-mode u32 addition. Leave all checked
    # workspace builds and their overflow settings intact.
    ins=(root/'web/src/route_instances.rs').read_text()
    a=ins.index('        while let Some(a) = arm {')
    walk=ins[a:ins.index('\n        }',a)+10]
    split=(root/'web/src/route_split.rs').read_text()
    def function(key):
        i=split.index('fn '+key+'(')
        return split[i:split.index('\n}',i)+2]
    start=split.index('        let mut style = String::from(',split.index('fn style_for('))
    style=split[start:split.index('        return style;',start)]
    a=ins.index('    let mut depths = vec![0isize; reached.len()];')
    depths=ins[a:ins.index('    if !plan.facts.flat_view.get()',a)]
    walk+='\n depths[0]}\nfn all_depths(plan:&Plan,reached:&[u32],slots:&Kept)->(Vec<isize>,bool){\n'+depths+'    (depths,framed_slots)\n'
    dst=work/'boundary-source.rs'
    dst.write_text('fn ancestor(plan:&Plan,mut arm:Option<usize>)->isize {let i=0;let mut depths=[0isize];\n'+walk+
        '}\n'+function('is_ancestor_route')+'\n'+function('has_resizable')+
        '\nfn declared(plan:&Plan,embed:bool,container:&str)->String{\n'+style+'style}\n')
    return str(dst)
