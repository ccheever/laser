from pathlib import Path

def compare_limits(s,execute):
    here=Path(__file__).parent.resolve()
    shim=(here/'adapter/profile.rs').read_text()
    clock=(s/'profile.rs').read_text().split('struct Instant',1)[1].splitlines()[0]
    (s/'profile_limits_adapter.rs').write_text(shim.replace('use std::time::Instant;','struct Instant'+clock))
    checks=[]
    for debug in ['yes','no']:
        for overflow in ['yes','no']:
            flags=['-Cdebug-assertions='+debug,'-Coverflow-checks='+overflow]
            if overflow=='no':flags+=['--cfg','pc_wrapping']
            execute('rustc','--edition=2021',here/'profile_limits.rs','-Ldependency='+str(s),
                    '--extern','pc_bridge='+str(s/'libpc_bridge.rlib'),*flags,'-o',s/'profile_limits')
            execute(s/'profile_limits')
            checks.append(dict(flags=flags,cases=7))
    return checks
