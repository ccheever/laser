from pathlib import Path
import os,json,re,platform
s=Path(os.environ['EC_DIR'])
a,n=map(int,re.search(r'(\d+)/(\d+) CheckIr sites approved',(s/'build.log').read_text()).groups())
t=int(re.search(r'(\d+)/(\d+) passed',(s/'test.log').read_text())[1])
pin=Path(os.environ.get('KPORT','.' ))/'compiler-pin'
report=dict(rust_pin='fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f',
 compiler_pin=pin.read_text().strip() if pin.exists() else os.environ['LASER_PIN'],
 host=platform.platform(),rungs={
  1:dict(commands=['laser build cost.lsrk --lean --release --emit-abi abi'],approved=a,residual=n-a,wasm_replays=t),
  2:dict(commands=['cargo run --offline --locked -p exact-engine-cost --example ec_vectors','laser test replay.lsrk','laser test mutant.lsrk'],three_arm_tests=t,mutants_rejected=1)})
Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
