import json
from pathlib import Path

def compare(s,r,run,flags,ev):
    (s/'command_block.rs').write_text('{\n'+Path('oracle/adapter/program.rs').read_text()+'\n}')
    (s/'encode_block.rs').write_text('{\n'+Path('oracle/adapter/encode.rs').read_text()+'\n}')
    run('rustc',*flags,'-L',s,'-lstatic=sc',Path('oracle/generated.rs').resolve(),'-o',s/'generated',cwd=r)
    out=s/'generated-inputs'
    out.mkdir(exist_ok=True)
    counts=json.loads(run(s/'generated',cwd=out))
    for entry in ('drive','history','command'):
        passed,refused=counts[entry]
        assert passed>0 and refused>0 and passed+refused>=1_000_000,counts
    ev['generated_inputs']=counts
    print('Generated input comparisons',counts,flush=True)
