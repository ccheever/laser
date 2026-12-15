"""Audit the constant default values separately from the runtime bridge."""
import os
from pathlib import Path

def check(work,run):
    root=Path(os.environ['CARGO_TARGET_DIR'])/'debug'
    deps=[root/'deps'] if (root/'deps').exists() else sorted((root/'build').glob('*/*/out'))
    response=work/'style-deps.txt'
    response.write_text(''.join('-Ldependency='+str(d)+'\n' for d in deps))
    libs=sorted(p for d in deps for p in d.glob('libexact_kernel_style-*.rlib'))
    run('rustc','--edition=2021','-O','oracle/defaults.rs','--extern','exact_kernel_style='+str(libs[0]),
        '@'+str(response),'-o',work/'style-defaults')
    count,ids,data=run(work/'style-defaults').splitlines()
    src=Path('code/defaults.lsrk').read_text()
    assert 'WEB_MUTATION_DEFAULTS: Slice[u8]=b"'+data+'"' in src
    assert all(f'ids[{i}]={v}\n' in src for i,v in enumerate(ids.split()))
    return int(count)
