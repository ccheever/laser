import os, platform, json, re, subprocess
from pathlib import Path
s=Path(os.environ['S'])
tests=json.loads((s/'tests.json').read_text())
assert tests['ok'] and len(tests['entries'])==1 and tests['entries'][0]['status']=='complete'
assert tests['passed'] and len(tests['arms'])==3
a,t,r=map(int,re.search(r'(\d+)/(\d+) CheckIr sites approved by Lean, (\d+) residual',(s/'build.log').read_text()).groups())
assert a+r==t
out=dict(host=platform.platform(),compiler=os.environ['K_PIN'],rust=os.environ['EXACT3_PIN'],
         rustc=subprocess.check_output(['rustc','--version'],text=True).strip())
assert out['compiler'][:12] in (s/'abi/bake.rs').read_text().splitlines()[0]
out['rung1']=dict(command='laser build bake.lsrk --target=native64 --release --lean --emit-abi abi --static-lib libbake.a',
                  approved=a,residual=r,wasm='laser build bake.lsrk --target=wasm32 --release --lean --wasm-export laser_gb_coordinate')
out['rung2']=dict(commands=['cargo build --offline --locked --release -p exact-gpu-bake --features vulkan',
   'python3 oracle/link.py','oracle > vectors && cmp vectors oracle/vectors','python3 oracle/replay.py',
   'laser test replay.lsrk --json','oracle scale','oracle hlsl','node oracle/wasm.js','python3 oracle/seeds.py'],
   vectors=len(Path('oracle/vectors').read_text().splitlines()), tests=tests['passed'],arms=tests['arms'],
   hlsl_generated=int((s/"hlsl").read_text()), native_generated=int((s/'scale').read_text()), wasm=int((s/'wasm-count').read_text()),
   refused=(s/'seeds').read_text().splitlines())
from adapter.count import results
out['integration']=results()
Path('evidence.json').write_text(json.dumps(out,indent=2)+'\n')
print(json.dumps(out))
