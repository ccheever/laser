import os, subprocess, re, sys, json
from pathlib import Path

work = Path.cwd()
pin=json.loads((Path(os.environ["RUST_TREE"])/"package.json").read_text())["packageManager"].split("@")[-1]
pinned=Path.home()/(".bun-"+pin)/"bin"
if (pinned/"bun").exists():
    os.environ["PATH"]=str(pinned)+os.pathsep+os.environ["PATH"]
subprocess.run([sys.executable, Path(__file__).with_name('overlay.py')],check=True)
os.environ.update(RUST_TEST_THREADS="4",SCHEMA_ABI=str(work/'abi/schema.rs'),CARGO_TARGET_DIR=str(work/'target'),
    CARGO_BUILD_BUILD_DIR=str(work/'build'), CARGO_PROFILE_DEV_DEBUG='0', RUSTFLAGS='-Lnative='+str(work))
counts = {}
for crate in ['exact-game-core','exact-game-drift']:
    path = work/(crate+'.log')
    with path.open('w') as log:
        proc = subprocess.run(['cargo','test','--offline','--locked','--no-fail-fast','-p',crate],
            cwd=work/'integrated/game',stdout=log,stderr=subprocess.STDOUT)
    text = path.read_text()
    if proc.returncode:
        print(text[-3500:])
        sys.exit(1)
    matches = re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored;',text)
    assert matches
    counts[crate] = dict(passed=sum(int(p) for p,_ in matches),ignored=sum(int(i) for _,i in matches))
    print(crate, counts[crate],flush=True)
Path('integration.json').write_text(json.dumps(counts))
