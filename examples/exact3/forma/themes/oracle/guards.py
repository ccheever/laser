"""Exercise each compiled binding through the integrated public or private API."""
from pathlib import Path
import os,re,subprocess
local=Path('themes/oracle')
def build(c,folder,linked):
    c.write(folder/'forma/examples/theme_guards.rs',(local/'guards.rs').read_text())
    env={'FORMA_ABI':str(c.abi)} if linked else {}
    c.cargo(folder,'build','-p','exact-forma','--example','theme_guards',env=env)
    return (c.target_dir/'integrated' if linked else c.target_dir)/'release/examples/theme_guards'

def observe(exe,skip=''):
    env=dict(os.environ,FORMA_SKIP=skip)
    p=subprocess.run([exe],env=env,capture_output=True,timeout=90)
    if p.returncode:
        assert skip and b'panicked at' in p.stderr,(skip,p.stderr[:600])
        return None
    return p.stdout

def compare(c,stock):
    target=c.work/'integrated'
    baseline=observe(build(c,stock,False))
    bindings=target/'laser-forma/src/lib.rs'
    original=bindings.read_text()
    changed=original
    names=[]
    for p in sorted(local.parent.glob('*.lsrk'))+[Path('exchange/winners.lsrk')]:
        for fn in re.findall(r'(?m)^pub fn (\w+)\(',p.read_text()):
            if p.parent.name=='exchange' and fn!='forma_import_winners':continue
            names.append(fn)
            hook='    if std::env::var("FORMA_SKIP").as_deref()==Ok("'+fn+'"){return Ok(Default::default())}\n'
            changed,n=re.subn(r'(?m)^pub fn '+fn+r'\(.*\{\n',lambda m:m[0]+hook,changed)
            assert n==1,fn
    calls=set(re.findall(r'k::(forma_\w+)\(',''.join(p.read_text() for p in (local/'adapter').glob('*.rs'))))
    assert set(names)==calls,set(names)^calls
    # A successful call with the wrong movement count must also be
    # observable. Corrupt only the private copy of the generated ABI.
    entry='pub fn forma_theme_settle('
    pos=changed.index("    Ok(out_ret)",changed.index(entry))
    changed=changed[:pos]+"""    if out_ret!=u32::MAX && std::env::var("FORMA_SKIP").as_deref()==Ok("wrong_moved") {dst[0]^=1}
    if out_ret!=u32::MAX && std::env::var("FORMA_SKIP").as_deref()==Ok("wrong_order")
        && u32::from_le_bytes(dst[4..8].try_into().unwrap())>=2 {
        for i in 8..12 {dst.swap(i,i+4)}
    }
"""+changed[pos:]
    replacements={
        "sheet":"dst[0]^=1",
        "literal":"if out_ret>=2 && dst[0]==4 { dst[1]=b'x' }",
        "replies":"""
        let read=|p:usize| u32::from_le_bytes(dst[p..p+4].try_into().unwrap()) as usize;
        let table=read(4);
        let mut offset=None;
        for i in 0..read(table) {
            let group=read(table+4+4*i);
            let values=read(group+8);
            if read(values)==0 {continue}
            let pair=read(values+4);
            let value=read(pair+4);
            if read(value)>0 && dst[value+4].is_ascii_digit() {
                offset=Some(value+4);
                break
            }
        }
        if let Some(p)=offset {dst[p]=if dst[p]==b'7' {b'8'} else {b'7'}}
        """,
        "axes":"if out_ret>13 { dst[4]=b'T' }",
    }
    for op, replacement in replacements.items():
        pos=changed.index("    Ok(out_ret)",changed.index("pub fn forma_theme_"+op+"("))
        hook='    if out_ret!=u32::MAX && std::env::var("FORMA_SKIP").as_deref()==Ok("alter_'+op+'") {'+replacement+'}\n'
        changed=changed[:pos]+hook+changed[pos:]
    c.write(bindings,changed)
    try:
        exe=build(c,target,True)
        control=observe(exe)
        if control!=baseline:
            for i,(a,b) in enumerate(zip(control.splitlines(),baseline.splitlines())):
                if a!=b:raise AssertionError((i,a[:260],b[:260]))
            raise AssertionError((len(control),len(baseline)))
        detected={}
        for fn in names:
            output=observe(exe,fn)
            if control!=output:detected[fn]='panic' if output is None else 'output'
        assert set(detected)==set(names),sorted(set(names)-set(detected))
        altered=observe(exe,"wrong_moved")
        assert altered!=control
        c.stage["changed_movement_count"]="panic" if altered is None else "output"
        reordered=observe(exe,"wrong_order")
        assert reordered is not None and reordered!=control
        c.stage['changed_retained_order']='output'
        c.stage['skipped_bindings']=detected
        c.stage['changed_theme_replies']={}
        for op in replacements:
            answer=observe(exe,"alter_"+op)
            assert answer!=control,op
            c.stage['changed_theme_replies'][op]='panic' if answer is None else 'output'
    finally:
        c.write(bindings,original)
