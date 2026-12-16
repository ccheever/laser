"""Run the actual counter paths with independent rustc integer and assertion settings."""
import json, os, subprocess
from pathlib import Path

d=Path(os.environ['EC_DIR'])
for target,src in [('counter.inc', Path(os.environ['RUST_TREE'])/'engine/cost/src/counter.rs'),
                   ('adapter-counter.inc', Path('oracle/adapter/counter.rs'))]:
    body=src.read_text().replace('//!','//')
    for cfg in ('target_os = "macos"', 'target_os="macos"'):
        body=body.replace(cfg,'ec_mock_counter')
    assert 'target_os' not in body and 'ec_mock_counter' in body
    (d/target).write_text(body)
(d/'profiles.rs').write_bytes(Path('oracle/profiles.rs').read_bytes())
data=[]
for overflow,debug in [('on','off'),('off','on'),('off','off'),('on','on')]:
    args=['rustc','--edition=2021','-O','--cfg','ec_mock_counter','-Adead_code',
          '-C','overflow-checks='+overflow,'-C','debug-assertions='+debug,
          '-C','link-arg=cost.o','profiles.rs','-o','profiles']
    subprocess.run(args,cwd=d,check=True)
    run=subprocess.run([d/'profiles'],cwd=d,text=True,stdout=subprocess.PIPE)
    print(overflow,debug,run.stdout,flush=True)
    run.check_returncode()
    assert run.stdout and ('rust=Err' in run.stdout)==(overflow=='on')
    data.append(dict(command=args,results=run.stdout.splitlines()))
(d/'profiles.json').write_text(json.dumps(data))

(d/'zeros.rs').write_bytes(Path('oracle/zeros.rs').read_bytes())
subprocess.run(['rustc','--edition=2021','-O','-C','link-arg=cost.o','zeros.rs','-o','zeros'],cwd=d,check=True)
with (d/'zeros.log').open('w') as log:
    subprocess.run([d/'zeros'],cwd=d,check=True,stdout=log)
print((d/'zeros.log').read_text())
