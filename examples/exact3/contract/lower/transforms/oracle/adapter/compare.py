"""Run the same supplementary fixtures with the linked K, after the stock suites."""
from pathlib import Path
import os,json,shutil,subprocess
work=Path.cwd()
dst=work/'integrated'
src=dst/'contract/lower/src'
ref=work/'reference/contract/lower/src'
for name in 'vectors schema_cases typed trees tx_tree attr_inputs inputs lowerer'.split():
    shutil.copyfile(ref/(name+'.rs'),src/(name+'.rs'))
if 'mod vectors;' not in (src/'lib.rs').read_text():
    with (src/'lib.rs').open('a') as f: f.write('\n#[cfg(test)] mod vectors;\n')
trace=work/'extra.trace'
trace.unlink(missing_ok=True)
env=dict(os.environ,TRANSFORMS_LIB=str(work),TRANSFORMS_TRACE=str(trace),
         TRANSFORM_VECTORS=str(work/'integrated.tsv'),TRANSFORM_DETAILS=str(work/'integrated-trees.txt'))
cmd=['cargo','test','--offline','--locked','-p','contract-lower','--lib','vectors::harvest_transforms']
subprocess.run(cmd,cwd=dst,env=env,check=True)
results={'command':' '.join(cmd),'reached':sorted(set(trace.read_text().splitlines()))}
for orig,actual in [('vectors.tsv','integrated.tsv'),('reference-trees.txt','integrated-trees.txt')]:
    a=(work/orig).read_text().splitlines()
    b=(work/actual).read_text().splitlines()
    assert len(a)==len(b)
    errors=[i+1 for i,(x,y) in enumerate(zip(a,b)) if x!=y]
    assert not errors,(actual,errors)
    results[actual]=len(a)
(work/'extra.json').write_text(json.dumps(results))
print(results)
