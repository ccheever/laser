"""Build the boundary reductions separately. A mismatch deliberately exits nonzero."""
from pathlib import Path
from stage import stage
import os, re, shutil, subprocess

work=Path(os.environ["CARGO_TARGET_DIR"])/"web_modules"
tmp=work/"repros"
tmp.mkdir(exist_ok=True,parents=True)
for p in Path("vendor/base").glob("*/*.lsrk"):
    shutil.copy(p,tmp)
shutil.copy("../types.lsrk",tmp)
body=stage(tmp)
for p in sorted(Path("repro").glob("*.lsrk")):
    if p.name!="octets.lsrk": body+='\n'+p.read_text()
stock=Path("oracle/stock-failures.txt").read_text()
compressed=int(re.search(r'products\.brotli = (\d+)',stock)[1])
ratchet=(Path(os.environ["RUST_TREE"])/"web/ratchets/products.toml").read_text()
limit=int(re.search(r'(?m)^brotli = (\d+)',ratchet)[1])
body+=f'''
pub fn test_web_modules_repro_products() -> bool:
	return web_modules_product_gate(compressed: {compressed}, limit: {limit})
'''
path=tmp/"boundary.lsrk"
path.write_text(body)
result=subprocess.run([os.environ["LASER"],"test",path,"--json"],capture_output=True,text=True)
print(result.stdout,result.stderr)
raise SystemExit(result.returncode)
