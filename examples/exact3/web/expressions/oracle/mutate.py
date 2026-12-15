import os,re,subprocess
from pathlib import Path
root=Path(os.environ['EXPR_ROOT'])
def definition(source,name):
    return re.search(r'(?m)^(?:pub )?(?:fn|record|const) '+name+r'\b[^\n]*(?:\n\t[^\n]*)*',source)[0]
text=(root/'vendor/base/006/text.lsrk').read_text()
s='\n'.join(definition(text,n) for n in ['base_scalar','base_validate'])+'\n'
s+=re.sub('^from .*','',Path('number_rows.lsrk').read_text(),flags=re.M)
Path('case.lsrk').write_text(s)
subprocess.run([os.environ['LASER'],'build','case.lsrk','--release','--lean','--target=wasm32','-o','case.wasm'],check=True)
subprocess.run(['node','oracle/wasm.mjs',Path.cwd()/'case.wasm'],cwd=root,check=True,timeout=5)
