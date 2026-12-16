"""One kmutate copy. Use the same public vectors and private witnesses."""
from pathlib import Path
import subprocess, tempfile
from gate import API, LASER, replay, LINE_SERVICES

shared=["shared.lsrk","core/budget.lsrk","core/pages.lsrk","core/lib.lsrk"]
paths=[API/p for p in shared]+[Path(p) for p in Path("SOURCES").read_text().split()]
paths.extend(API/"shared"/(p+".lsrk") for p in LINE_SERVICES)
paths.extend(Path("oracle",p+".lsrk") for p in ("shape_abi","line_abi","adapter_ops"))
src="\n".join(p.read_text() for p in paths)+"\n"
rows=Path("oracle/vectors.jsonl").read_text().splitlines()
suite=replay("\n".join(line for line in rows if line.startswith("{")))
with tempfile.TemporaryDirectory() as work:
    k=Path(work,"fault.lsrk")
    wasm=k.with_suffix(".wasm")
    k.write_text(src+suite.replace("pub fn test_", "@export_abi\npub fn test_"))
    subprocess.run([LASER,"build",k,"--target=wasm32","--dev","--force-all-checks",
                    "--wasm-ld-arg","-z","--wasm-ld-arg","stack-size=1048576","-o",wasm],check=True)
    # A flipped binary-search condition can leave lo == hi forever.
    subprocess.run(["node","oracle/wasm.mjs",wasm,str(suite.count("pub fn test_"))],
                   check=True,timeout=30)
