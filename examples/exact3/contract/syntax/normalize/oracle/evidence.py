import os,json,re,platform,subprocess
from pathlib import Path
def counts(file,pattern):
    return list(map(int,re.search(pattern,Path(file).read_text()).groups()))
approved,sites=counts("verify.log",r"(\d+)/(\d+) sites Lean-certified")
passed,total=counts("parity.log",r"(\d+)/(\d+) passed")
assert passed==total
report=dict(compiler=os.environ["K_PIN"],exact3=os.environ["EXACT3_PIN"],host=platform.platform(),
 rustc=subprocess.check_output(["rustc","--version"],text=True).strip(),
 rung1=dict(command="laser verify graph.lsrk --lean",approved=approved,residual=sites-approved),
 rung2=dict(command="./check.sh (laser test cases.lsrk)",capture=Path('calls.log').read_text().strip(),
 vectors=len(Path("vectors.txt").read_text().splitlines()),tests=passed,mutation=Path('seed.log').read_text().splitlines()[-1]))
Path("evidence.json").write_text(json.dumps(report,indent=2)+"\n")
