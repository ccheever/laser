from pathlib import Path
import json
import os
import sys
import subprocess


def measure(run,oracle):
    log=run('cargo','build','--offline','--locked','--release','--message-format=json','-p','exact-game-core',
            cwd=Path(os.environ['RUST_TREE'])/'game')
    paths=sorted({Path(f).parent for line in log.splitlines() for f in json.loads(line).get('filenames',[])})
    Path('bench.rs').write_text((oracle/'bench.rs').read_text())
    run('rustc','--edition=2021','-O','-Coverflow-checks=yes','bench.rs','--extern',
        f"exact_game_core={os.environ['CARGO_TARGET_DIR']}/release/libexact_game_core.rlib",
        *[f'-Ldependency={d}' for d in paths],'-Lnative=.','-lstatic=tools','-o','bench')
    print('pair,order,clip_10000_rust_ns,clip_10000_k_ns,rust_peak_kib,k_peak_kib')
    for i in range(7):
        pair={}
        order=['rust','k'][::1 if i%2==0 else -1]
        for name in order:
            proc=subprocess.Popen(['./bench',name],stdout=subprocess.PIPE)
            value=proc.stdout.read()
            _,st,used=os.wait4(proc.pid,0)
            proc.returncode=os.waitstatus_to_exitcode(st)
            assert not proc.returncode
            pair[name]=(int(value),int(used.ru_maxrss)//(1024 if sys.platform=='darwin' else 1))
        print(i,order[0],pair['rust'][0],pair['k'][0],pair['rust'][1],pair['k'][1],sep=',')
