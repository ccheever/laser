import re
from group_runner import work,oracle,run,evidence


def controls():
    code=(oracle/'controls.rs').read_text()
    calls=set(re.findall(r'k_(\w+)::(cli_\w+)\(',code))
    source='\n'.join(p.read_text() for p in (oracle/'adapter').glob('*.rs'))
    source+=(oracle/'adapter/install.py').read_text()
    assert calls==set(re.findall(r'k_(\w+)::(cli_\w+)\(',source))
    modules=sorted({m for m,_ in calls})
    libraries=['-lstatic='+name for name in modules]
    for module,entry in [('', 'control'),*sorted(calls)]:
        prefix=''
        for name in modules:
            abi=(work/f'abi/{name}.rs').read_text()
            if name==module:
                start=abi.index('{',abi.index('pub fn '+entry+'('))+1
                stop=abi.index('\n}',start)
                abi=abi[:start]+' Ok(Default::default())'+abi[stop:]
            prefix+='mod k_'+name+' {\n'+abi+'\n}\n'
        (work/'controls.rs').write_text(prefix+code)
        run(2,'seed_'+entry,['rustc','--edition=2024','-Awarnings','controls.rs',
                             '-Lnative=.',*libraries,'-o','controls'])
        text=run(2,'probe_'+entry,['./controls'],exits=(101,) if module else (0,))
        if module:
            assert entry in text
            evidence['rungs']['2'][-1]['refused']=True
    evidence['adapter_controls']={'entries':len(calls),'refused':sum(
        step.get('refused') is True for step in evidence['rungs']['2'] if step['name'].startswith('probe_'))}
