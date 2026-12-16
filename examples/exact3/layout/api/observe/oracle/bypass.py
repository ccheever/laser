"""Run a passing Rust client, then bypass each adapter binding in isolation."""
from work import *

def bypass():
    text=(OUT/'observe.rs').read_text()
    driver=Path('oracle/bypass.rs').read_text()
    adapter='\n'.join(p.read_text() for p in Path('oracle/adapter').glob('*') if p.suffix in ('.rs','.py'))
    names=set(re.findall(r'(?:observe_k|k)::(la_\w+)',adapter))
    # Preserve witnesses for the old direct APIs now reached inside K.
    names.update(['la_obs_overlay_view','la_obs_find','la_obs_erase','la_obs_range'])
    assert names and names==set(re.findall(r'\b(la_\w+)\(',driver))
    for name in sorted(names):
        pattern=r'^pub fn '+name+r'\(.*\) -> Result<.*> \{$'
        early=f'\nif std::env::args().nth(1).as_deref()==Some("{name}") {{ eprintln!("bypassed {name}"); return Ok(Default::default()); }}'
        text,n=re.subn(pattern,lambda m:m[0]+early,text,flags=re.M)
        assert n==1,name
    (OUT/'bypass.rs').write_text(text+'\n'+driver)
    run('rustc','--edition=2024','bypass.rs',f'-Lnative={OUT}','-lstatic=observe','-o','bypass')
    run(OUT/'bypass')
    for name in sorted(names):
        proc=subprocess.run([OUT/'bypass',name],cwd=OUT,capture_output=True,text=True)
        assert proc.returncode and 'bypassed '+name in proc.stderr and 'assertion' in proc.stderr,(name,proc.stderr)
    print('Rust binding bypasses rejected',len(names))
    return sorted(names)
