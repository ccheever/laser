"""Link a recorder to the exact Cargo artifacts of the locked binary crate.

Corpus is a binary, so rustc takes a private copy of its modules. Append recorder
functions or install the requested private call-site probes. No cargo target is edited.
"""
import json
import os
from pathlib import Path
import shutil
from check import OUT, RUST, SRC, run


def compile_oracle(name, main, additions=None, libraries=()):
    manifest=SRC.parent
    # A recorder only needs the locked, pristine crate. Keep its Cargo lock
    # independent of the long-running integrated parity and corpus suites.
    target=Path(os.environ['CARGO_TARGET_DIR'])/'layout-corpus-oracle'
    stream=run('cargo','test','--target-dir',target,'--no-run','--bin','exact-layout-corpus','--release','--locked','--offline','-p',
               'exact-layout-corpus','--message-format=json',cwd=RUST)
    deps={}
    for event in map(json.loads,(x for x in stream.splitlines() if x.startswith(b"{"))):
        if event['reason']=='compiler-artifact':
            for f in event['filenames']:
                if f.endswith('.rlib'): deps[event['target']['name']]=Path(f)
    stage=OUT/(name+'-src')
    stage.mkdir(exist_ok=True)
    for item in (RUST/'layout').iterdir():
        if item.name!='corpus' and not (stage/item.name).exists():
            (stage/item.name).symlink_to(item)
    stage=stage/'corpus/src'
    shutil.copytree(SRC,stage,dirs_exist_ok=True)
    if not (stage.parent/"data").exists(): (stage.parent/"data").symlink_to(manifest/"data")
    for file,addition in (additions or {}).items():
        p=stage/file
        p.write_text(addition(p.read_text()) if callable(addition) else p.read_text()+'\n'+addition+'\n')
    (stage/'probe.rs').write_text((SRC/'main.rs').read_text().split('fn run(')[0]+main)
    flags=['--cfg','test','--edition=2024','-Awarnings','-O','-Clto=thin']
    for path in sorted(set(p.parent for p in deps.values())):
        flags.extend(['-L','dependency='+str(path)])
    for dep in ('exact_layout','exact_layout_block','exact_layout_columns','exact_layout_flex',
                'exact_layout_grid','exact_text','exact_text_balance','serde_json','sha2'):
        flags.extend(['--extern',dep+'='+str(deps[dep])])
    for lib in libraries:
        flags.extend(['-Lnative='+str(OUT),'-lstatic='+lib])
    exe=OUT/name
    run('rustc',stage/'probe.rs',*flags,'-o',exe,
        env={'CARGO_MANIFEST_DIR':str(manifest),'LC_LIB':str(OUT)})
    return exe


def grammar(lib):
    program=Path('oracle/grammar.rs').read_text()
    exe=compile_oracle('grammar_'+lib,program,libraries=[lib])
    result=json.loads(run(exe))
    assert all(sum(counts)>=1_000_000 and min(counts)>0 for counts in result.values())
    return result
