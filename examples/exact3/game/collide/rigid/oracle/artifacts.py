"""Resolve externs and transitive dependency directories from this Cargo build."""
import json
from pathlib import Path

def build_flags(run,work,base,packages,release=False):
    args=['--release'] if release else []
    for p in packages:
        args+=['-p','exact-game-'+p]
    log=run('cargo','build','--offline','--locked','--message-format=json',
            '--target-dir',base,*args,cwd=work)
    dirs=set()
    libs={}
    for line in log.splitlines():
        if not line.startswith('{'):continue
        item=json.loads(line)
        if item['reason']!='compiler-artifact':continue
        for name in item['filenames']:
            path=Path(name)
            if path.suffix in ('.rlib','.rmeta','.dylib','.so'):
                dirs.add(path.parent)
            if path.suffix=='.rlib':
                libs[item['target']['name']]=path
    flags=[]
    for folder in sorted(dirs):flags+=['-L',f'dependency={folder}']
    for p in packages:
        crate='exact_game_'+p.replace('-','_')
        flags+=['--extern',f'{crate}={libs[crate]}']
    return flags
