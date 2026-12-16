"""After the integrated tests, exercise the live Rust cold consumer with forged ABI replies."""
from work import *

def verify():
    root=OUT/'saved-faults'
    root.mkdir(exist_ok=True)
    bindings=(OUT/'observe.rs').read_text()
    for name,stage,edit in [
        ('la_obs_saved_change','before','if op==2 && mode=="skip_dirty" {return Ok(1);}'),
        ('la_obs_saved_read','after','if out_ret && mode=="serial" {reply[1]^=1;}'),
        ('la_saved_view','after','if out_ret && mode=="child" && !dst.is_empty() {dst[0]=0;}'),
    ]:
        start=bindings.index('pub fn '+name+'(')
        at=bindings.index('{',start)+1 if stage=='before' else bindings.index('    Ok(out_ret)',start)
        bindings=bindings[:at]+'\n    let mode=std::env::var("OBS_FAULT").unwrap();\n    '+edit+'\n'+bindings[at:]
    file=root/'observe.rs'
    file.write_text(bindings)
    lib=root/'libobserve_k.rlib'
    run('rustc','--edition=2024','--crate-type=rlib','--crate-name=observe_k','-Copt-level=3',
        file,f'-Lnative={OUT}','-lstatic=observe','-o',lib)
    flags='\x1f'.join([f'-Ldependency={root}',f'--extern=observe_k={lib}'])
    expected={r for r in (ROOT/'oracle/rows.txt').read_text().splitlines() if r.startswith('6 ')}
    assert expected
    results={}
    for mode in ['control','skip_dirty','serial','child']:
        rows=root/(mode+'.txt')
        rows.write_text('')
        env=dict(os.environ,OBS_ROWS=str(rows),OBS_FAULT=mode,CARGO_TARGET_DIR=str(root/'target'),
                 CARGO_ENCODED_RUSTFLAGS=flags)
        log=run('cargo','test','--offline','--locked','-p','exact-layout','--lib','cold_bookmark_vectors',
                '--','--test-threads=1',cwd=OUT/'integrated',env=env)
        assert 'cold_bookmark_vectors ... ok' in log
        actual=set(rows.read_text().splitlines())
        assert len(actual)==len(expected),mode
        changed=len(actual-expected)
        assert changed==(0 if mode=='control' else len(expected)),mode
        results[mode]=dict(traces=len(actual),different=changed)
        print(mode,len(actual),'traces,',changed,'different',flush=True)
    return results

if __name__=='__main__':verify()
