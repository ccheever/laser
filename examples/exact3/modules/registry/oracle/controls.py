"""Prove that each interface uses its K answer, even if the call itself remains."""
import json
import os
from pathlib import Path
import re
import shutil
import subprocess

# For each public adapter, change one valid binding result after the FFI call.
# A second executable still calls the adapter, then substitutes the Rust answer.
empty = 'dst[..5].copy_from_slice(&[1,0,0,0,6]); out_ret=5;'
failure = 'dst[0]=33; out_ret=-4;'
probes = {
    'all_roster_packages': ('', {'roster':empty}),
    'all_first_party_schemas': ('', {'schemas':empty}),
    'build_full_host_support_table': ('', {'support':'out_ret=0;'}),
    'build_toolchain_manifest': ('"v", &"x".repeat(64)', {'manifest':failure}),
    'sanitize_public_release_record': ('''API::PublicReleaseRecord{
        app_id:"a".into(), release_compat_id:"r".into(), toolchain_digest:"d".into(),
        artifact_digests:Default::default(), diagnostics:vec!["host".into()]},
        "", "host", ""''', {'sanitize':'dst[10]=98;'}),
    'write_declarations': ('', {'plan':failure, 'step':'if out_ret==11 {state[2]=0;}' }),
    'messages': ('vec!["one".into(),"two".into()]', {'messages':'out_ret=0;'}),
    'main': ('', {'main':'out_ret=0;'}),
}

def exercise(crate, original, target):
    src=crate/'src'
    examples=crate/'examples'
    lib=src/'lib.rs'
    k=src/'k.rs'
    adapter=lib.read_text()
    ffi=k.read_text()
    entries=set(re.findall(r'^pub fn (\w+)\(',adapter,re.M))-{'grow'}
    entries.update(re.findall(r'^fn (main)\(',(src/'bin/export_declarations.rs').read_text(),re.M))
    assert entries==set(probes),entries
    bindings={b:code for _,changes in probes.values() for b,code in changes.items()}
    used=set(re.findall(r'k::mr_(\w+)',adapter+(src/'host.rs').read_text()+(src/'bin/export_declarations.rs').read_text()))
    assert used==set(bindings),used
    for name,code in bindings.items():
        pat=r'(pub fn mr_'+name+r'\(.*?\n)    Ok\(out_ret\)'
        injection='    if std::env::var("MR_FAULT").as_deref()==Ok("'+name+'") {'+code+'}\n'
        ffi,n=re.subn(pat,lambda m:m[1]+injection+'    Ok(out_ret)',ffi,flags=re.S)
        assert n==1
    k.write_text(ffi)
    shutil.copyfile(original/'src/lib.rs',src/'stock.rs')
    lib.write_text(adapter+'\npub mod stock;\n')
    examples.mkdir()
    positive=[]
    for name,(args,changes) in probes.items():
        if name=='main':
            source=(original/'src/bin/export_declarations.rs').read_text()
            source=source.replace('fn main() {','''fn main() {
                let _=exact_module_registry::k::mr_main(2,false,b"", &mut [0;128]).unwrap();''')
        else:
            call='API::'+name+'('+args+')'
            actual=call.replace('API','exact_module_registry')
            expected=call.replace('API','exact_module_registry::stock')
            if name=='messages':
                expected=r'["one","two"].join("\n")'
            positive.append(f'"{name}" => println!("{{:?}}", {actual}),')
            source=f'''fn main() {{
                let _=std::hint::black_box({actual});
                println!("{{:?}}", {expected});
            }}'''
        (examples/f'bypass_{name}.rs').write_text(source)
    (examples/'probe.rs').write_text('fn main(){match std::env::args().nth(1).unwrap().as_str(){\n'
        +'\n'.join(positive)+'\n_ => unreachable!(),}}')
    cmd=['cargo','build','--offline','--locked','-p','exact-module-registry','--examples','--bins']
    subprocess.run(cmd,cwd=crate,check=True)
    refused={}
    for name,(_,changes) in probes.items():
        bypass=target/'examples'/('bypass_'+name)
        real=target/'export-declarations' if name=='main' else target/'examples/probe'
        def observe(binary, fault=''):
            p=subprocess.run([binary,name],cwd=crate,capture_output=True,
                             env=dict(os.environ,MR_FAULT=fault),timeout=120)
            assert p.returncode in ([0,1] if name=='main' else [0]),p.stderr
            return p.returncode,p.stdout,p.stderr
        stock=observe(bypass)
        assert observe(real)==stock,name
        refused[name]=[]
        for fault in changes:
            assert observe(real,fault)!=stock,(name,fault,'adapter discarded K answer')
            assert observe(bypass,fault)==stock,(name,fault,'invalid bypass control')
            refused[name].append(fault)
        print('Rust answer substitution refused',name,flush=True)
    return dict(command=' '.join(cmd), entries=len(entries), refused=len(refused),
                perturbed_bindings=sum(map(len,refused.values())), controls=refused)

def run():
    report=json.loads(Path('evidence.json').read_text())
    work=Path(os.environ['TMPDIR']).resolve()/'workspace'
    ref=Path(os.environ['RUST_TREE']).resolve()
    assert work!=ref and (work/'.registry-reference').is_file()
    crate=work/'modules/registry'
    files=[crate/'src/lib.rs',crate/'src/k.rs']
    old=[f.read_bytes() for f in files]
    assert not (crate/'examples').exists() and not (crate/'src/stock.rs').exists()
    try:
        controls=exercise(crate,ref/'modules/registry',Path(os.environ['CARGO_TARGET_DIR']).resolve()/'debug')
    finally:
        for f,b in zip(files,old):f.write_bytes(b)
        (crate/'src/stock.rs').unlink(missing_ok=True)
        if (crate/'examples').is_dir():shutil.rmtree(crate/'examples')
    clean=['cargo','build','--offline','--locked','-p','exact-module-registry','--bins']
    subprocess.run(clean,cwd=crate,check=True)
    assert report['rung3']['missing_declaration_refused']
    report['integration']['rung3']=True
    report['integration']['substitutions']=controls
    report['integration']['commands'].append('python3 -B oracle/controls.py')
    report['integration']['commands'].append(' '.join(clean))
    Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')

if __name__=='__main__':
    run()
