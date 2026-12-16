"""Build only the vector entry points for the file being mutated."""
from pathlib import Path
import os, re, shutil, subprocess, sys
from stage import stage
from proofs import WRITERS

name=sys.argv[1]
cases={'plan':'midi activities facts page','deps':'clock store ready','clock':'clock',
       'surface':'facts','facts':'facts page','tree':'tree','layout':'measure',
       'settle':'schedule closure finite','walk':'preorder request','session':'turn',
       'publication':'flags catalog','view_index':'preorder fragments'}
groups=cases.get(name,name).split()
exports=['cli_'+WRITERS[k] for k in groups]
source=subprocess.check_output(['python3','join.py'],text=True)
if name in ('lint','facts','computed'):
    # These closures each borrow a single K module.
    parts={m[1]:m[0] for m in re.finditer(r'^(?:@export_abi\n)?(?:pub )?(?:fn|record|const) (\w+).*?(?=\n[^\t]|\Z)',source,re.M|re.S)}
    needed=set(exports)
    while True:
        extra={word for k in needed for word in re.findall(r'\b\w+\b',parts[k]) if word in parts}
        if extra<=needed: break
        needed.update(extra)
    prefix='from "text.lsrk" import base_validate'+(', base_scalar' if name=='facts' else '')
    if name=='computed':
        shutil.copyfile('vendor/style_api.lsrk','style_tree.lsrk')
        prefix='from "style_tree.lsrk" import KsTreeBatch, ks_style_tree_new, ks_style_node_ref_value, ks_style_node_ref_set, ks_style_node_ref_lend, ks_style_node_ref_computed_row'
    source=prefix+'\n'+'\n\n'.join(v for k,v in parts.items() if k in needed)+'\n'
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
