import os,re,subprocess
from pathlib import Path
from stage import defs,join
base=Path(__file__).resolve().parents[1]
root=Path.cwd()
os.chdir(base)
src=join()
for p in root.glob("*.lsrk"):
    if p.name=="mutant.lsrk": continue
    src=src.replace(Path(p.name).read_text(),p.read_text())
deps=[
    defs('../types.lsrk','WebSpan'),
    defs('vendor/base/text.lsrk','base_compare base_find base_scalar base_validate base_emit base_encode_scalar'),
    defs('vendor/base/number.lsrk','base_digits'),
    defs('vendor/base/json.lsrk','base_unit base_unquote'),
    defs('vendor/base/radix.lsrk','base_nibble base_hex4 base_hex4_strict')]
src=re.sub('^from .*$', '', src,flags=re.M)
cases=Path('oracle/private.lsrk')
if cases.exists(): src+='\n'+cases.read_text()
path=root/'mutant.lsrk'
path.write_text('\n'.join(deps+[src]))
module=root/'mutant.wasm'
subprocess.run([os.environ['LASER'],'build',path,'--release','--lean','--target=wasm32','-o',module],check=True)
subprocess.run(['node','oracle/wasm.mjs',module,'oracle/vectors.tsv','oracle/fixtures.tsv','oracle/probes.tsv','oracle/census.tsv'],check=True,timeout=8)
