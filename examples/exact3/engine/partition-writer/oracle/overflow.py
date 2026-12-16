"""Compile the actual consumer functions with independent Rust codegen settings."""
from stock import P,base
import re, subprocess

def compare(commands):
    source=(base/'abi/writer.rs').read_text()
    for unit,name in [('lib','dispatch'),('worker','discarded')]:
        code=P('oracle/adapter/src',unit+'.rs').read_text()
        source+=re.search(r'\nfn '+name+r'\(.*?\n\}',code,re.S)[0]+'\n'
    path=base/'overflow.rs'
    path.write_text(source+P('oracle/overflow.rs').read_text())
    results={}
    for checks in ['yes','no']:
        for debug in ['yes','no']:
            flags=f'-C overflow-checks={checks} -C debug-assertions={debug}'
            cmd=['rustc','--edition=2021',str(path),*flags.split(),'-L',str(base),'-l','static=pw','-o',str(base/'overflow')]
            commands.append(' '.join(cmd).replace(str(base),'$BUILD')+' && $BUILD/overflow')
            subprocess.run(cmd,check=True)
            count=int(subprocess.check_output([base/'overflow'],text=True))
            assert count>0
            results[flags]=count
    print('overflow',results)
    return results
