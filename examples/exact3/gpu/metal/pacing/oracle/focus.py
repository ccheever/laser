from pathlib import Path
import sys,shutil,os
root=Path(os.environ["CARGO_TARGET_DIR"])/"metal_pacing"
key=sys.argv[1]
sweep=root/("sweep-"+key)
sweep.mkdir(exist_ok=True)
for file in root.glob("*.lsrk"):
    if file.name!='cases.lsrk':shutil.copy(file,sweep)
for file in Path(".").glob("*.lsrk"):shutil.copy(file,sweep)
source=Path("oracle/"+key+"_replay.lsrk").read_text()
calls={"cell": ("gm_test_cell(",), "jobs": ("gm_test_job(", "gm_test_plan(", "gm_pacing_control(")}
expr=[e for e in Path("oracle/vectors").read_text().splitlines() if e.startswith(calls[key])]
assert expr
for i in range(0,len(expr),8):
    source+=f"\npub fn test_gm_pacing_{key}_{i}() -> bool:\n\tfacets fuel\n"
    for e in expr[i:i+8]:source+=f"\tif not ({e}): return false\n"
    source+="\treturn true\n"
(sweep/"cases.lsrk").write_text(source)
# The generated cases include the exact selected vectors. Only these
# providers are reachable from this focused entry. No vendored files.
import hashlib
pin=os.environ["K_PIN"]
providers={"cell":["gm_pacing_store","shared"],"jobs":["gm_pacing_jobs","shared","rows"]}
digest=hashlib.sha256(pin.encode())
for stem in ["cases"]+providers[key]:
    data=(sweep/(stem+".lsrk")).read_bytes()
    digest.update(stem.encode()+b"\0"+len(data).to_bytes(8,"little")+data)
print(key,pin,digest.hexdigest(),len(expr),sep="\t")
