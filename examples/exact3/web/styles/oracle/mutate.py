"""Compile the edited writer with its direct verification and byte dependencies."""
from pathlib import Path as P
import re,subprocess,os
root=P.cwd()
os.chdir(P(__file__).resolve().parents[1])
text=next(P('vendor/base').glob('*/text.lsrk')).read_text()
deps=[re.search(r'(?m)^pub fn '+name+r'\b[^\n]*(?:\n\t[^\n]*)*',text)[0]
      for name in ['base_scalar','base_validate']]
path=root/'joined.lsrk'
path.write_text('\n'.join(deps)+'\n'+re.sub('^from .*','',(root/'escape.lsrk').read_text()))
path.write_text(path.read_text()+'\n'+P('oracle/private.lsrk').read_text())
if os.environ['STYLE_EDIT']=='option_color.lsrk':
    from dependencies import closure
    from cases import options
    path.write_text(path.read_text()+'\n'+closure('plan_bytecode_instructions plan_reader_new')+'\n'+(root/'option_color.lsrk').read_text()+'\n'+options())
binary=root/'mutated.wasm'
subprocess.run([os.environ['LASER'],'build',path,'--lean','--release','--target=wasm32','-o',binary],check=True)
subprocess.run(['node','oracle/wasm.mjs',binary],check=True,timeout=8)
