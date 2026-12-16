"""Check each rendered Rust operation and exercise its actual generated binding."""
from pathlib import Path
import hashlib,json,re,sys,tempfile,os,subprocess,runpy
from collections import Counter

here=Path(__file__).resolve().parent
pin=here/'adapter.json'
owners=['forma_levels','forma_params','forma_uses']
def sha(s):return hashlib.sha256(s.encode()).hexdigest()
def entries(s):
    # Both the pinned Rust sources and the replacement fragments have
    # module or impl indentation. Keep the actual function body verbatim.
    for m in re.finditer(r'^(?P<sp>    |)(?:pub(?:\(crate\))? )?fn (\w+)(?:<[^>\n]*>)?\(',s,re.M):
        end=re.search('^'+m['sp']+r'}$',s[m.end():],re.M)
        if not end:continue
        yield m[2],s[m.start():m.end()+end.end()]

def inventory(src,rust):
    result={}
    for m in owners:
        ref=dict(entries((rust/('contract/cli/src/'+m+'.rs')).read_text()))
        rendered=(src/(m+'.rs')).read_text()
        changed={}
        for name,body in entries(rendered):
            if ref.get(name)==body: continue
            key=name
            while key in changed:key+='_'
            changed[key]=dict(sha=sha(body),bindings=re.findall(r'cli_k::(cli_\w+)\(',body),stock=name if name in ref else None)
        result[m]=dict(entries=changed,sha=sha(rendered))
    for m in ['fp','fp_packet','lib']:
        result[m]=dict(sha=sha((src/(m+'.rs')).read_text()))
    return result

def verify_sources(src,rust):
    actual=inventory(src,rust)
    expected=json.loads(pin.read_text())
    for m,record in expected.items():
        if actual[m]!=record:raise ValueError('unreviewed adapter change in '+m)
    return actual

def render(root,rust):
    runpy.run_path(str(here/'adapter/install.py'))['render'](root,rust)

def source_controls(root,rust):
    manifest=verify_sources(root,rust)
    # Invoke the very same build as the normal adapter. All faults
    # must fail its admission step, before invoking the Rust compiler.
    build=runpy.run_path(str(here/'adapter/install.py'))['build']
    controls=[]
    for m in owners:
        path=root/(m+'.rs')
        original=path.read_text()
        reference=dict(entries((rust/('contract/cli/src/'+m+'.rs')).read_text()))
        for name,body in entries(original):
            if name not in reference or body==reference[name]:continue
            # Construct one reverted body at a time, and one variant
            # retaining the complete original K path before the fallback.
            for tag,variant in [('stock',reference[name]),('discard',body[:body.index('{')+1]+'\n        let _ = (|| {'+body[body.index('{')+1:-1]+'})();\n'+reference[name][reference[name].index('{')+1:])]:
                path.write_text(original.replace(body,variant,1))
                try:build(root.parent,root,rust)
                except ValueError as e:
                    assert str(e).endswith('in '+m)
                else:raise AssertionError('survived '+m+'::'+name+' '+tag)
                finally:path.write_text(original)
            controls.append(m+'::'+name)
    return controls,sorted({k for m in owners for e in manifest[m]['entries'].values() for k in e['bindings']})

# Each expression is one valid ABI boundary. Public text comparisons
# and arbitrary codes have separate generated Rust differential runs.
probes={
'design_path_in':'true,u32::MAX,true,false,true,1',
'library':'&z,&mut dst',
'fp_step':'&z,24,0,false,&mut u,&mut dst',
'fp_visit':'&[],&[],false,&mut u,&mut dst',
'fp_changed':'&[],&[],&[]',
'fp_changed_text':'b"file",&mut dst',
'fp_short':'b"dir#Name",b"x",4,&mut dst',
'fp_projection':'&z,0,0,&mut u,&mut w,&mut a,&mut h',
'fp_package_text':'&z,0,&[1,2],2,4,b"msg",&mut u,&mut dst',
'fp_message':'b"msg",&[],&mut u,&mut w,&mut dst',
'fp_diagnose':'&z,b"msg",&[],b"file",b"id",1,2,true,&mut u,&mut w,&mut a,&mut m,&mut e,&mut f,&mut dst',
'bare':'b"name"',
'names':'b"x a!",b"a"',
'fp_answer':'&z,24,1,0,&mut dst',
'fp_setting':'&z,24',
'fp_role':'&z,b"role"',
'fp_reference':'&z,24',
'designs_read':'false,b"label",&mut dst',
'designs_parsed':'&[0,1,0],&mut u',
'params_of':'0,true,false',
'fp_member':'0,true,true',
'shown_index_fmt_debug':'&mut dst',
'hide':'b"param.test"',
'aliases':'&z,&mut u',
'motion_sites':'&z',
'icon_sites':'&z',
'fp_pinned':'&z,4,4,&mut u',
'fold_with':'2,false',
'edit_design_token_in':'3,false,false',
'edit_design_token':'false,false,&mut dst',
'fp_restore':'b"publish",b"disk",&mut dst',
'shown':'&z,2,&mut dst',
'relative_files':'b"file",true',
'motion_instances':'&z,4,4,1,1,&mut u',
'fp_plan_sites':'&z,&mut dst',
'fp_nodes':'&z,b"x",1,1,&mut u',
}
def runtime(oracle,work,rust,run):
    with tempfile.TemporaryDirectory(dir=work) as d:
        root=Path(d)
        render(root,rust)
        controls,names=source_controls(root,rust)
    assert names==sorted('cli_'+n for n in probes), set(names)^{'cli_'+n for n in probes}
    source=(work/'abi/forma.rs').read_text()
    tests=[]
    # A witness changes the return *after* the real ABI succeeds.
    # Each negative program either skips the ABI or discards that
    # witnessed value and returns the unaltered scalar instead.
    for name in names:
        args=probes[name[4:]]
        start=source.index('pub fn '+name+'(')
        end=source.index('\n}',start)
        body=source[start:end]
        assert 'LaserError::from_status(st)?;' in body and 'Ok(out_ret)' in body
        ty=re.search(r'Result<(\w+),',body)[1]
        poison='!out_ret' if ty=='bool' else 'out_ret ^ 1'
        check='!answer' if ty=='bool' else 'answer ^ 1'
        body=body.replace('Ok(out_ret)',f'''crate::CALLED.set(true);
    let witnessed=if crate::MODE.get()>0 {{ {poison} }} else {{out_ret}};
    if crate::MODE.get()==3 {{return Ok(out_ret)}}
    Ok(witnessed)''')
        body=body.replace('    let mut out_ret',f'''    if crate::MODE.get()==2 {{return Ok(crate::ANSWER.get() as {ty})}}
    let mut out_ret''' if ty!='bool' else '''    if crate::MODE.get()==2 {return Ok(crate::ANSWER.get()!=0)}
    let mut out_ret''')
        source=source[:start]+body+source[end:]
        tests.append(f'''{{
        let mut call=|| k::{name}({args}).unwrap();
        MODE.set(0);
        let answer=call();
        ANSWER.set(answer as u64);
        for mode in 1..=3 {{
            CALLED.set(false); MODE.set(mode);
            let actual=call();
            let refused=!CALLED.get() || actual!=({check});
            assert_eq!(refused,mode!=1,"{name} {{mode}}");
        }}
        println!("{name}");
    }}''')
    (work/'witness.rs').write_text(source)
    (work/'controls.rs').write_text('''use std::cell::Cell;
thread_local!{static CALLED:Cell<bool>=Cell::new(false);static MODE:Cell<u32>=Cell::new(0);static ANSWER:Cell<u64>=Cell::new(0);}
mod k{include!("witness.rs");}
fn main(){
    let mut a=[0;24];let mut h=[0;24];let mut m=[0;256];let mut e=[0;256];let mut f=[0;256];let z=[0u8;64];let mut u=[0u32;24];let mut w=[0u32;24];let mut dst=[0u8;512];
'''.replace('>=','> =')+'\n'.join(tests)+'\n}\n')
    run(['rustc','--edition=2024','-Awarnings','-O','controls.rs','-L','.','-lstatic=forma'])
    observed=run(['./controls']).splitlines()
    assert observed==names
    print('Adapter bodies restored and refused',len(controls),'binding skips and discarded results refused',len(observed),flush=True)
    return dict(build='adapter/install.py build',stage='before rustc',rendered_stock=controls,source_refused=len(controls),source_discard_refused=len(controls),
                runtime_bindings=observed,skipped_refused=len(observed),discarded_refused=len(observed))
if __name__=='__main__':
    w=Path(os.environ['CARGO_TARGET_DIR'])/'fp'
    r=Path(os.environ['RUST_TREE'])
    if sys.argv[1:] == ['inventory']:
        with tempfile.TemporaryDirectory(dir=w) as d:
            render(Path(d),r)
            pin.write_text(json.dumps(inventory(Path(d),r),indent=2)+'\n')
    else:runtime(here,w,r,lambda cmd:subprocess.check_output(cmd,cwd=w,text=True))
