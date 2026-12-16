"""Every K binding used by the installed adapter must affect an observed result."""
import re, subprocess, os
from pathlib import Path

# The native-only producer, measured path and grid run with the image profile.
native={'apple_snapshot_'+s for s in ('inert','title','next','visit','visit_reorders','finish','base','measure')}
native.update(('scene_sparse_update','apple_snapshot_pixels'))

def instrument(work, tree, profile=False):
    driver=tree/'apple/examples'/('shot_native.rs' if profile else 'shot_vectors.rs')
    # Delay publication when the injected entry will return the Rust transcript.
    driver.write_text(r"""
macro_rules! println {
    ($($a:tt)*) => {{ if std::env::var_os("SHOT_FALLBACK").is_none() { std::println!($($a)*); } else { let _=format!($($a)*); } }}
}
"""+driver.read_text())
    fallback=Path('oracle/fallback.rs').read_text()
    installed='\n'.join((tree/'apple/src'/name).read_text() for name in ('snapshot.rs','observation.rs'))
    called=set(re.findall(r'\bk::((?:apple_snapshot_|scene_sparse_)\w+)\(',installed))
    assert native <= called, native-called
    selected=sorted(native if profile else called-native)
    src=work/'abi/shot.rs'
    lines=[]
    current=None
    for line in src.read_text().splitlines():
        m=re.match(r'pub fn (\w+)\(.*-> Result<(\w+),',line)
        if m and m[1] in selected:
            current,kind=m.groups()
            lines.append(line)
            lines.append(f'    if std::env::var("SHOT_SKIP").as_deref()==Ok("{current}") {{ return Ok(Default::default()); }}')
            continue
        if current and line.strip()=='Ok(out_ret)':
            lines.append(f'    if std::env::var_os("SHOT_TRACE").is_some() {{ eprintln!("SHOT:{current}"); }}')
            lines.append(f'    super::substitute_stock("{current}");')
            wrong='!out_ret' if kind=='bool' else 'if out_ret==0 {1} else {0}'
            lines.append(f'    if std::env::var("SHOT_REPLACE").as_deref()==Ok("{current}") {{ return Ok({wrong}); }}')
            current=None
        lines.append(line)
    src.write_text('\n'.join(lines)+'\n'+fallback)
    if not profile:
        owner=work/'branchesabi/branches.rs'
        text=owner.read_text()
        for method in sorted(set(re.findall(r'\.0\.(stage|span)\(',installed))):
            label='branches_'+method
            selected.append(label)
            start=text.index('    pub fn r#'+method+'(')
            a=text.index('\n',start)
            b=text.index('\n    }',a)
            entry=text[a:b].rsplit('\n',1)
            text=text[:a]+f"""
        if std::env::var("SHOT_SKIP").as_deref()==Ok("{label}") {{ return Ok(Default::default()); }}
        {entry[0]}
        let out = {entry[1].strip()}?;
        if std::env::var_os("SHOT_TRACE").is_some() {{ eprintln!("SHOT:{label}"); }}
        super::substitute_stock("{label}");
        if std::env::var("SHOT_REPLACE").as_deref()==Ok("{label}") {{ return Ok({'!out' if method=='stage' else 'if out==0 {1} else {0}'}); }}
        Ok(out)"""+text[b:]
        owner.write_text(text+fallback)
    return selected

def check(binary,work,expected,record,selected):
    stock=work/'stock-answer.txt'
    stock.write_text(expected)
    def observe(skip='',replace='',fallback=False):
        env=dict(os.environ,SHOT_TRACE='1',SHOT_SKIP=skip,SHOT_REPLACE=replace)
        if fallback: env['SHOT_FALLBACK']=str(stock)
        p=subprocess.run([binary],env=env,cwd=work,capture_output=True,text=True,timeout=120)
        return p.returncode,p.stdout,re.findall(r'^SHOT:(\w+)$',p.stderr,re.M)
    code,data,calls=observe()
    assert not code and data==expected
    record['adapter_calls']={name:calls.count(name) for name in selected}
    record['bypass']={}
    record['replace']={}
    record['fallback']={}
    def depends(code,result): return bool(code or result!=data)
    for name in selected:
        assert name in calls,name
        for mode in ('bypass','replace'):
            code,result,trace=observe(skip=name) if mode=='bypass' else observe(replace=name)
            assert (name in trace)==(mode=='replace'),(name,mode)
            assert depends(code,result),(name,mode)
            record[mode][name]='exit' if code else 'vectors'
        code,result,trace=observe(replace=name,fallback=True)
        assert trace and trace[-1]==name and not code and result==expected,name
        assert not depends(code,result),name
        record['fallback'][name]='no observed dependence'
    record['controls']={k:len(record[k]) for k in ('adapter_calls','bypass','replace','fallback')}
    print('R9',record['controls'],flush=True)
