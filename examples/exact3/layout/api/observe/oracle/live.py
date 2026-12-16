"""Observe successful foreign calls from actual Rust jobs, including a stock fallback control."""
from work import *

def adapter_names():
    rust='\n'.join(p.read_text() for p in Path('oracle/adapter').glob('*') if p.suffix in ('.rs','.py'))
    return set(re.findall(r'(?:observe_k|k)::(la_\w+)',rust))

def live():
    root=OUT/'runtime'
    root.mkdir(exist_ok=True)
    text=(OUT/'observe.rs').read_text()
    names=adapter_names()
    for name in names:
        start=text.index('pub fn '+name+'(')
        at=text.index('    Ok(out_ret)',start)
        text=text[:at]+'''    static SEEN:std::sync::Once=std::sync::Once::new();
    SEEN.call_once(|| {
        if let Some(p)=std::env::var_os("OBS_HITS") {
            std::fs::write(std::path::PathBuf::from(p).join("NAME"),b"").unwrap();
        }
    });
'''.replace('NAME',name)+text[at:]
    file=root/'observe.rs'
    file.write_text(text)
    lib=root/'libobserve_k.rlib'
    run('rustc','--edition=2024','--crate-type=rlib','--crate-name=observe_k','-Copt-level=3',
        file,f'-Lnative={OUT}','-lstatic=observe','-o',lib)
    flags='\x1f'.join([f'-Ldependency={root}',f'--extern=observe_k={lib}'])
    work=root/'workspace'
    shutil.copytree(OUT/'integrated',work,dirs_exist_ok=True)
    def invoke(tag,package,*args):
        folder=root/tag
        if folder.is_dir():shutil.rmtree(folder)
        folder.mkdir()
        rows=folder/'rows.txt'
        rows.write_text('')
        env=dict(os.environ,OBS_HITS=str(folder),OBS_ROWS=str(rows),CARGO_TARGET_DIR=str(root/'build'),
                 CARGO_ENCODED_RUSTFLAGS=flags)
        log=run('cargo','test','--offline','--locked','-p',package,*args,'--','--include-ignored',
                '--test-threads=1',cwd=work,env=env)
        assert 'test result: ok.' in log
        hits={p.name for p in folder.glob('la_*')}
        print(tag,len(hits),'active bindings',flush=True)
        return hits
    covered=invoke('layout','exact-layout','--lib','--tests')
    covered|=invoke('grid','exact-layout-grid','--lib','--tests')
    print('Unseen adapter bindings',sorted(names-covered),flush=True)
    assert covered==names,sorted(names-covered)
    field=Path('layout/api/src/incremental/children.rs')
    before=invoke('previous','exact-layout','--lib','previous_child_vectors')
    entry='la_step_context_previous_child'
    assert entry in before
    # Restore the actual stock Rust body, leaving its K name in a comment.
    rust=(RUST/field).read_text()
    body=[]
    replace_fn(rust,'previous_child',lambda b:body.append(b) or b)
    f=work/field
    f.write_text(replace_fn(f.read_text(),'previous_child',lambda b:'\n// k::'+entry+'\n'+body[0]))
    after=invoke('fallback','exact-layout','--lib','previous_child_vectors')
    assert before-after=={entry} and entry not in after
    return dict(entries=sorted(covered),rust_fallback_rejected=entry)
if __name__=='__main__':print(live())
