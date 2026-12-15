"""Only publish checked logs."""
import hashlib, json, os, platform, re, subprocess
from pathlib import Path
group = Path(__file__).resolve().parents[1]
def pin(name, key):
    p=Path(os.environ.get("KPORT","."))/(name+"-pin")
    return os.environ.get(key) or p.read_text().strip()
def match(file, pattern):
    return tuple(map(int, re.search(pattern,Path(file+".log").read_text()).groups()))
approved, total, residual = match("build", r"(\d+)/(\d+) CheckIr sites approved by Lean, (\d+) residual")
assert total==approved+residual and match("wasm",r"LEAN (\d+)/(\d+)")== (approved,total)
tests,n=match("test",r"(\d+)/(\d+) passed")
assert tests==n and n>0
result={
    "compiler_pin": pin("compiler","K_PIN"), "exact3_pin":pin("exact3","EXACT3_PIN"),
    "rustc": subprocess.check_output(["rustc","--version"],text=True).strip(),
    "host":platform.platform(),
    "module_sha256":hashlib.sha256(Path("joined.lsrk").read_bytes()).hexdigest(),
    "rungs":{
        "1":{"commands":[line for line in (group/"check.sh").read_text().splitlines() if '"$LASER" build' in line],
             "approved":approved,"sites":total,"residual":residual},
        "2":{"commands":["cargo build --offline --locked --release -p contract-syntax","./clauses","laser test tests.lsrk"],
             "tests":tests, "clause_windows":Path("clauses.bin").stat().st_size//5}
    }
}
(group/"evidence.json").write_text(json.dumps(result,indent=2)+"\n")
