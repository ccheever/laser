from pathlib import Path
import re, shutil

def instrument(source,target):
    # Record successful calls after the generated wrapper checks the K status.
    def mark(m):
        name=m[1]
        code='''
    static HIT: std::sync::Once = std::sync::Once::new();
    HIT.call_once(|| {
        if let Some(dir)=std::env::var_os("INPUTS_CALL_LOG") {
            std::fs::write(std::path::PathBuf::from(dir).join("NAME"), []).unwrap();
        }
    });'''.replace('NAME',name)
        if name=='ai_arm':
            code+='\n    if std::env::var_os("INPUTS_FAIL_ARM").is_some() {return Ok(false)}'
        return m[0]+code
    pattern=r'pub fn (ai_\w+|ea_scroll|apple_links_\w+)\(.*?LaserError::from_status\(st\)\?;'
    output,n=re.subn(pattern,mark,source.read_text(),flags=re.S)
    assert n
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
    instrument(root/'abi/inputs.rs',dst/'bindings.rs')
    instrument(root/'fixture_abi/fixture.rs',dst/'json_k.rs')
    with (dst/'lib.rs').open('a') as lib:
        lib.write('\nmod json_k;\nmod bindings;\nuse bindings::ffi as k;\n')
    for path in sorted(Path('oracle/adapter').glob('*.inc')):
        for fragment in path.read_text().split('// @')[1:]:
            name,body=fragment.split('\n',1)
            target=dst/('entries.rs' if name=='arm' else path.stem+'.rs')
            target.write_text(replace(target.read_text(),name,body))
    mac=dst/'worker_mac.rs'
    fields='    ready: Option<u64>,\n    waiting: Option<u64>,'
    assert mac.read_text().count(fields)==1
    mac.write_text(mac.read_text().replace(fields,'    words: [u64; 4],'))
    from .patch import patch
    patch(dst)
    for path in src.rglob('*.rs'):
        if 'test' in str(path.relative_to(src)):
            assert path.read_bytes()==(dst/path.relative_to(src)).read_bytes()
    return dst
