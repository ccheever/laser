"""Time the wide argument-list path against equivalent and shipping Rust."""
import os
from pathlib import Path
import shutil
import subprocess
from modules import stage
from bench import benchmark

root=Path(os.environ['CARGO_TARGET_DIR'])/'shapes-wide'
root.mkdir(parents=True,exist_ok=True)
stage(root)
sources=[Path('writer.lsrk')]+sorted(p for p in Path('.').glob('*.lsrk') if p.name!='writer.lsrk')
(root/'shapes.lsrk').write_text('\n'.join(p.read_text() for p in sources))
subprocess.run([os.environ['LASER'],'build',root/'shapes.lsrk','--release','--lean',
                '--static-lib',root/'libshapes.a','--emit-abi',root],check=True)
rust=(Path(os.environ['RUST_TREE'])/'web/src/component_factories.rs').read_text()
start=rust.index('    let remaining = total_params.')
forward=rust.index('            let mut passed =',start)
tail=rust.index('    let mut inner = call_body;',forward)
# Only the forwarded branch is requested. No curried fields or expression callbacks.
body='fn stock(total_params:usize,caller_action_idx:u32)->String {\nlet curried_count:usize=0;\n'
body+=rust[start:rust.index('    let mut curried_vals',start)]
body+='let curried_vals:Vec<String>=Vec::new();\nlet call_body={\n'
body+=rust[forward:rust.index('        } else {',forward)]+'};\n'+rust[tail:rust.index('\n}',tail)+2]
(root/'stock.rs').write_text(body)
shutil.copy('oracle/adapter/bridge.rs',root)
shutil.copy('oracle/wide.rs',root)
subprocess.run(['rustc','--edition=2021','-O','wide.rs','-L.','-lstatic=shapes','-o','wide'],
               env=dict(os.environ,BINDINGS=str(root/'shapes.rs')),cwd=root,check=True)
subprocess.run([root/'wide','verify'],check=True)
pins=dict(compiler_pin=os.environ['K_PIN'],rust_pin=os.environ['EXACT3_PIN'],
          rustc=subprocess.check_output(['rustc','--version'],text=True).strip())
os.environ.pop('SHAPES_DIRECT',None)
benchmark(root/'wide',pins,'wide-stock')
os.environ['SHAPES_DIRECT']='1'
benchmark(root/'wide',pins,'wide-direct')
