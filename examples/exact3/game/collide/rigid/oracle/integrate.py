"""Compare test identities against both original Cargo packages on this host."""
from pathlib import Path
import re


def stage(run,s,here):
    run('ar','rcs',s/'librigid.a',s/'rigid.o')
    run('python3',here/'oracle/adapter/stage.py')


def passed(log):
    cases={'rigid':[], 'physics-sources':[]}
    for block in re.split(r'(?=^ +(?:Running |Doc-tests ))',log,flags=re.M):
        m=re.search(r'test result: ok\. (\d+) passed; 0 failed; 0 ignored;',block)
        if not m: continue
        title=block.splitlines()[0]
        package='physics-sources' if 'exact_game_physics_sources' in title else 'rigid'
        # Compare test names, including doctests, without target paths or hashes.
        names=re.findall(r'^test (.+) \.\.\. ok$',block,re.M)
        assert len(names)==int(m[1]),block[-500:]
        cases[package].extend(names)
    assert all(cases.values()),cases
    return {pkg:sorted(names) for pkg,names in cases.items()}


def integrate(run,s,here,game,e):
    e['integration']={}
    for profile in ['debug','release']:
        args=['--release'] if profile=='release' else []
        for name,work,dest in [('rust',game,s.parent),('k',s/'overlay/game',s/'target')]:
            output=run('cargo','test','--offline','--locked',*args,'--target-dir',dest,
                       '-p','exact-game-rigid-source','-p','exact-game-physics-sources',
                       '--no-fail-fast',cwd=work)
            (s/f'{name}-{profile}.log').write_text(output)
            observed=passed(output)
            if name=='rust': expected=observed
            else: assert expected==observed,(profile,expected,observed)
        counts={pkg:len(tests) for pkg,tests in observed.items()}
        e['integration'][profile]=counts
        print(profile,counts,flush=True)
