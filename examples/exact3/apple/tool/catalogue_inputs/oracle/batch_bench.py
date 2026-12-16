"""Extract the producer and adapter used by the private linked run."""
from pathlib import Path
import json,os,subprocess

def build(w):
    rust=(Path(os.environ['RUST_TREE'])/'apple/tool/src/build/catalogue.rs').read_text()
    start=rust.index('        let packages = recipes',rust.index('    fn load_recipes('))
    collectors=rust[start:rust.index('        let inputs = inputs::Inputs::load(',start)]
    funcs=rust[rust.index('fn flag<'):rust.index('fn recipe_configs(')]
    funcs+=rust[rust.index('fn package('):rust.index('fn archive_path(')]
    (w/'original.rs').write_text(funcs)
    adapter=Path('oracle/adapter/discovery.rs').read_text().split('// Each job has one descriptor.')[0]
    (w/'encode.rs').write_text(adapter)
    sdks=[[],[]]
    for line in Path('oracle/vectors.jsonl').read_text().splitlines():
        row=json.loads(line)
        if row[0]=='recipe':
            _,sim,i,args=row
            assert i==len(sdks[sim]) and not any(set(s)&set('\n\t\r') for s in args)
            if i==50:
                assert args==[]  # End of the SDK, not an empty command.
                continue
            sdks[sim].append('\t'.join(args))
    (w/'recipes.txt').write_text('\n\n'.join('\n'.join(rows) for rows in sdks))
    code=Path('oracle/batch_bench.rs').read_text()
    (w/'batch_bench.rs').write_text(code.replace('// COLLECT',collectors))
    subprocess.run(['rustc','--edition=2021','-O','batch_bench.rs','-L',w,
                    '-lstatic=catalogue','-o','batch_bench'],cwd=w,check=True)
    subprocess.run([w/'batch_bench','check'],check=True)
