"""Build only the vector entry points for the file being mutated."""
from pathlib import Path
import os, re, shutil, subprocess, sys
from stage import stage
from proofs import WRITERS

name=sys.argv[1]
cases={'plan':'midi activities facts page','deps':'clock store ready','clock':'clock',
       'surface':'facts','facts':'facts page','tree':'tree','layout':'measure',
       'settle':'schedule closure finite','walk':'preorder request','session':'turn',
       'publication':'flags','view_index':'preorder fragments'}
groups=cases.get(name,name).split()
exports=['cli_'+WRITERS[k] for k in groups]
source=subprocess.check_output(['python3','join.py'],text=True)
if name in ('lint','facts'):
    # These two closures use only the shared text module.
    parts={m[1]:m[0] for m in re.finditer(r'^(?:@export_abi\n)?(?:pub )?(?:fn|record|const) (\w+).*?(?=\n[^\t]|\Z)',source,re.M|re.S)}
    needed=set(exports)
    while True:
        extra={word for k in needed for word in re.findall(r'\b\w+\b',parts[k]) if word in parts}
        if extra<=needed: break
        needed.update(extra)
    source=('from "text.lsrk" import base_validate'+(', base_scalar' if name=='facts' else ''))+'\n'+'\n\n'.join(v for k,v in parts.items() if k in needed)+'\n'
else:
    stage(Path.cwd(),Path.cwd())
shutil.copyfile('vendor/base/text.lsrk','text.lsrk')
Path('fast.lsrk').write_text(source)
flags=[x for fn in exports for x in ('--wasm-export','laser_'+fn)]
subprocess.run([os.environ['LASER'],'build','fast.lsrk','--dev','--lean','--target=wasm32',*flags,'-o','bake.wasm'],check=True)
cases=[s for s in Path('oracle/vectors.tsv').read_text().splitlines() if s.split('\t')[0] in groups]
assert cases
Path('fast.tsv').write_text('\n'.join(cases)+'\n')
subprocess.run(['node','oracle/wasm.js','fast.tsv','fast'],timeout=18,check=True)
