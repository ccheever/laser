from pathlib import Path
import json,os,platform,re,subprocess
def read(p): return Path(p).read_text()
a,b=map(int,re.search(r'(\d+)/(\d+) sites Lean-certified',read('verify.log')).groups())
report=dict(compiler=os.environ['K_PIN'],exact3=os.environ['EXACT3_PIN'],host=platform.platform(),rustc=subprocess.check_output(['rustc','--version'],text=True).strip(),
    lean=dict(command='laser verify joined.lsrk --lean --target=native64',approved=a,residual=b-a),
    replay=dict(command='laser test tests.lsrk',passed=int(re.search(r'(\d+)/\d+ passed',read('parity.log')).group(1)),selectors=len(read('launch.txt').splitlines()),mutation='laser test mutant.lsrk',rejected='FAIL test_cs_launch' in read('mutant.log'),harvest=read('harvest.txt').strip()))
Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
