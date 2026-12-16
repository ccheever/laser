"""Recompile the observed adapter once per discarded result."""
import json
import os
from pathlib import Path
from check import OUT, RUST, SRC, run


def discard_builds(names,env):
    # Ask Cargo for the pinned artifacts. The output layout is not stable.
    target=Path(os.environ['CARGO_TARGET_DIR'])/'layout-corpus-oracle'
    log=run('cargo','test','--target-dir',target,'--no-run','--bin','exact-layout-corpus',
            '--release','--offline','--locked','-p','exact-layout-corpus','--message-format=json',cwd=RUST)
    deps={}
    for line in log.splitlines():
        if line.startswith(b'{'):
            message=json.loads(line)
            if message['reason']=='compiler-artifact':
                for path in message['filenames']:
                    if path.endswith('.rlib'):
                        deps[message['target']['name']]=Path(path)
    flags=[]
    for parent in sorted({p.parent for p in deps.values()}):
        flags.extend(['-L','dependency='+str(parent)])
    for name in ('exact_layout','exact_layout_block','exact_layout_columns','exact_layout_flex',
                 'exact_layout_grid','exact_text','exact_text_balance','serde_json','sha2'):
        flags.extend(['--extern',name+'='+str(deps[name])])
    # Keep one crate name and incremental cache. Only the selected forwarding
    # branch changes between builds. The compilation settings preserve
    # release overflow behavior and the library under test is optimized.
    probe=OUT/'captures_native-src/corpus/src/probe.rs'
    args=OUT/'discard.args'
    args.write_text('\n'.join([str(probe),'--edition=2024','--cfg','test','-Awarnings',
        '-Cdebug-assertions=off','-Coverflow-checks=off','-Cincremental='+str(OUT/'discard-cache'),
        *flags,'-Lnative='+str(OUT),'-lstatic=captures'])+'\n')
    refused=[]
    exe=OUT/'discard'
    build_env=dict(LC_LIB=str(OUT),CARGO_MANIFEST_DIR=str(SRC.parent))
    for name in names:
        run('rustc','@'+str(args),'--cfg',f'lc_discard="{name}"','-o',exe,env=build_env)
        result=run(exe,name,env=env,failure=True)
        assert ('stock fallback for '+name).encode() in result,(name,result[-600:])
        refused.append(name)
    return refused
