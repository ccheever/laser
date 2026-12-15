from pathlib import Path
import hashlib, json, os, platform, re, subprocess

src = Path(__file__).resolve().parents[1]
def pin(name, fallback):
    path = Path(os.environ.get("KPORT","."))/(name+"-pin")
    return path.read_text().strip() if path.exists() else os.environ[fallback]

def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()

def numbers(path, pattern):
    m = re.search(pattern, Path(path).read_text())
    assert m, path
    return tuple(map(int,m.groups()))

passed, total = numbers('parity.log', r'(\d+)/(\d+) passed')
assert passed == total
approved, sites = numbers('verify.log', r'(\d+)/(\d+) sites Lean-certified')
data = dict(
    compiler=pin("compiler","K_PIN"), exact3=pin("exact3","EXACT3_PIN"),
    laser_sha256=digest(os.environ["LASER"]), host=platform.platform(),
    rustc=subprocess.check_output(["rustc","--version"],text=True).strip(),
    module=digest("joined.lsrk"), vectors=digest("answers.tsv"),
    build=dict(command="./check.sh build", targets=["native64","wasm32"],
               lean_approved=approved, residual=sites-approved),
    replay=dict(command="./check.sh (laser test cases.lsrk)", tests=total,
                vectors=len(Path("answers.tsv").read_text().splitlines())))
(src/"evidence.json").write_text(json.dumps(data,indent=2)+"\n")
