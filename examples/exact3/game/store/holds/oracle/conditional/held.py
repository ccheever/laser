"""Supplement both unmodified Cargo suites with the same private guard test."""
import hashlib
import json
import shutil
from pathlib import Path


def build(rust,game,work,run):
    log=run('env','CARGO_TARGET_DIR='+str(work/'held-target'),'cargo','build','--offline',
            '--locked','--message-format=json','-p','exact-game-data',cwd=rust/'game')
    data,=[file for line in log.splitlines() if line.startswith('{')
           for item in [json.loads(line)] if item.get('target',{}).get('name')=='exact_game_data'
           for file in item.get('filenames',[]) if file.endswith('.rlib')]
    binaries=[]
    for tree,kind in [(rust/'game','stock'),(game,'adapted')]:
        dest=work/('held-'+kind)
        shutil.copytree(tree/'store/src',dest,dirs_exist_ok=True)
        with (dest/'guard.rs').open('a') as out:
            out.write(Path('holds/oracle/conditional/held.rs').read_text())
        binary=dest/'unit'
        flags=['-L',work,'-l','static=gs','-l','static=holds'] if kind=='adapted' else []
        run('rustc','--edition=2021','--test',dest/'lib.rs','--extern','exact_game_data='+data,
            *flags,'-o',binary,cwd=tree)
        binaries.append(binary)
    outputs=[]
    for binary in binaries:
        path=binary.with_suffix('.bin')
        path.unlink(missing_ok=True)
        run('env','HOLDS_SCALAR_OUTPUT='+str(path),binary,'--exact','guard::conditional::held_scalar')
        outputs.append(path.read_bytes())
    stock,adapted=outputs
    assert stock==adapted and len(stock)==9_000_000
    changes=stock[::9].count(1)
    assert changes==700_000
    stats=dict(cases=len(stock)//9,changes=changes,seed=0x11830043,
               sha256=hashlib.sha256(stock).hexdigest())
    print('Held scalar',stats,flush=True)
    return (*binaries,stats)
