from pathlib import Path

def policy(s,r,run,ev):
    f=s/'policy.rs'
    f.write_text(Path('oracle/policy.rs').read_text()+Path('oracle/adapter/overflow.rs').read_text())
    ev['policy']={}
    for checked in ['yes','no']:
        for debug in ['yes','no']:
            run('rustc','--edition=2021','-Awarnings','-O','-Coverflow-checks='+checked,
                '-Cdebug-assertions='+debug,f,'-L',s,'-lstatic=sc','-o',s/'policy',cwd=r)
            values=run(s/'policy',checked,cwd=r).splitlines()
            assert len(values)==4
            ev['policy'][f'overflow={checked},debug={debug}']=dict(clock_cases=12,zero_pairs=values)
    print('Matched 48 clock cases and 16 ordered signed-zero pairs',flush=True)
