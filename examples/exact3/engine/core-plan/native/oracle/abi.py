"""Cross-check staged native rows with the released ABI and pinned dependencies."""
import json
from pathlib import Path
import re
import shutil
from check import run, rust, work, oracle


def compare():
    log=run(2,'cargo','test','--offline','--locked','--no-run','--message-format=json',
            '-p','exact-core-plan','-p','exact-core-cost',cwd=rust)
    paths=set()
    for line in log.splitlines():
        if not line.startswith('{'): continue
        ev=json.loads(line)
        if ev.get('reason')=='build-script-executed' and 'exact-scene' in ev['package_id']:
            table=Path(ev['out_dir'])/'scene-native.rs'
        for f in ev.get('filenames',[]):
            if f.endswith(('.rlib','.so','.dylib')):
                paths.add(f.rsplit('/',1)[0])
                if ev['target']['name']=='exact_core': core=f
    text=table.read_text()
    vocab=text[text.index('pub fn native_command('):text.index('pub fn uikit_style(')]
    (work/'vocabulary.rs').write_text(vocab[:vocab.rindex('///')])
    words=sorted(set(re.findall(r'"([a-z0-9-]+)"',vocab)))
    (work/'keywords.txt').write_text('\n'.join(words)+'\n')
    shutil.copyfile(oracle/'abi.rs',work/'abi.rs')
    (work/'abi.args').write_text(''.join(f'-Ldependency={p}\n' for p in sorted(paths)))
    run(2,'rustc','--edition=2024','@abi.args','--extern',f'exact_core={core}',
        '-Lnative=native','-lstatic=native','abi.rs')
    run(2,'./abi',keywords=len(words))
