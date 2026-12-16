from pathlib import Path
import re, shutil

def instrument(source,target):
    # Record successful calls after the generated wrapper checks the K status.
    def mark(m):
        name=m[1]
        code='''
    crate::bindings::record("NAME");'''.replace('NAME',name)
        if name=='ai_arm':
            code+='\n    if std::env::var_os("INPUTS_FAIL_ARM").is_some() {return Ok(false)}'
        return m[0]+code
    pattern=r'pub fn (ai_\w+|ea_scroll|apple_links_\w+)\(.*?LaserError::from_status\(st\)\?;'
    output,n=re.subn(pattern,mark,source.read_text(),flags=re.S)
    assert n
    if target.name=='bindings.rs':
        output+=Path('oracle/adapter/trace.rs').read_text()
    target.write_text(output)

def replace(text, name, body):
    match=re.search(r'^( *)[^\n]*?\bfn '+name+r'\b[^\{]*\{',text,re.M)
    assert match,name
    indent=match[1]
    end=text.index('\n'+indent+'}',match.end())
    lines=''.join('\n'+indent+'    '+line for line in body.strip().splitlines())
    return text[:match.end()]+lines+text[end:]

def install(tree,root):
    dst=root/'apple/inputs'
    src=tree/'apple/inputs'
    for part in ['inputs','transport']:
        shutil.copytree(tree/'apple'/part,root/'apple'/part,dirs_exist_ok=True)
    fixtures=Path('engine/cost/fixtures')
    (root/fixtures).mkdir(parents=True,exist_ok=True)
    shutil.copyfile(tree/fixtures/'rows.contract',root/fixtures/'rows.contract')
    shutil.copyfile(tree/"apple/link_table.rs",root/"apple/link_table.rs")
    instrument(root/'abi/inputs.rs',dst/'bindings.rs')
    instrument(root/'fixture_abi/fixture.rs',dst/'json_k.rs')
    with (dst/'lib.rs').open('a') as lib:
        lib.write('\nmod json_k;\nmod bindings;\nuse bindings::ffi as k;\n')
    for path in sorted(Path('oracle/adapter').glob('*.inc')):
        for fragment in path.read_text().split('// @')[1:]:
            name,body=fragment.split('\n',1)
            target=dst/('entries.rs' if name=='arm' else path.stem+'.rs')
            target.write_text(replace(target.read_text(),name,body))
    with (dst/'worker_commands.rs').open('a') as commands:
        commands.write(Path('oracle/adapter/lock.rs').read_text())
    mac=dst/'worker_mac.rs'
    fields='    ready: Option<u64>,\n    waiting: Option<u64>,'
    assert mac.read_text().count(fields)==1
    mac.write_text(mac.read_text().replace(fields,'    words: [u64; 4],'))
    from .patch import patch
    patch(dst)
    lifecycle(dst)
    for path in src.rglob('*.rs'):
        if 'test' in str(path.relative_to(src)):
            assert path.read_bytes()==(dst/path.relative_to(src)).read_bytes()
    return dst

def lifecycle(dst):
    p=dst/'worker.rs'
    text=p.read_text()
    for name,body in [
        ('run','self.advance_input(0,None,None).0.unwrap()'),
        ('open','self.advance_input(1,Some(url),None).1.unwrap()'),
        ('resize','self.advance_input(2,None,Some(viewport)).0.unwrap()'),
        ('drop','''let (request,wake)={
    let mut m=self.meta.0.lock().unwrap();
    let request=m.input_publication(2,self.worker.is_some());
    if request&1!=0 {self.meta.1.notify_all()}
    (request,if request&4!=0 {m.wake.take()} else {None})
};
#[cfg(not(exact_host_appkit))]
if request&8!=0 {self.worker.take().unwrap().stop_and_join()}
drop(wake);''')
    ]:
        text=replace(text,name,body)
    text,n=re.subn(r'm.ready_cond = true;\s*meta_construct.1.notify_all\(\);',
                   'if m.input_publication(0,true)&1!=0 {meta_construct.1.notify_all()}',text)
    assert n==2
    a=text.index('m.publish_seq = m.publish_seq.wrapping_add(1);')
    b=text.index('                };',a)
    text=text[:a]+'''let request=m.input_publication(1,true);
                    if request&1!=0 {meta_wake.1.notify_all()}
                    if request&2!=0 {m.wake.clone()} else {None}
'''+text[b:]
    p.write_text(text+Path('oracle/adapter/lifecycle.rs').read_text())
