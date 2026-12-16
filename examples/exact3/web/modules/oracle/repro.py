"""Build the boundary reductions separately. A mismatch deliberately exits nonzero."""
from pathlib import Path
from stage import stage
import json, os, re, shutil, subprocess, sys

work=Path(os.environ["CARGO_TARGET_DIR"])/"web_modules"
tmp=work/"repros"
tmp.mkdir(exist_ok=True,parents=True)
for p in Path("vendor/base").glob("*/*.lsrk"):
    shutil.copy(p,tmp)
shutil.copy("../types.lsrk",tmp)
body=stage(tmp)
for p in sorted(Path("repro").glob("*.lsrk")):
    if p.name not in ("octets.lsrk","arena_bound.lsrk"): body+='\n'+p.read_text()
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
result=subprocess.run([os.environ["LASER"],"test",path,"--json","--native-timeout-ms","3600000"],capture_output=True,text=True)
if result.stderr: print(result.stderr, file=sys.stderr)
report=json.loads(result.stdout)
assert report["test_report_version"]==2 and not report["entry_errors"]
entry,=report["entries"]
assert entry["status"]=="complete" and Path(entry["path"]).resolve()==path.resolve()
entry["path"]=path.name
for error in report["failures"]: error["path"]=path.name
assert report["passed"]+report["failed"]==len(entry["tests"])
print(json.dumps(report,indent=2))
raise SystemExit(result.returncode)
