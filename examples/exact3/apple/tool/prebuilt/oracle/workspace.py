from pathlib import Path
import shutil, os, subprocess
root=Path.cwd()
tree=Path(os.environ['TMPDIR']).resolve()/'rust-tree'
if os.environ.get('LANE_ROOT'):
    prior=Path(os.environ['LANE_ROOT'])/'scratch/reference'
    if (prior/'.prebuilt-copy').is_file(): tree=prior
source=Path(os.environ.get('RUST_TREE','')).resolve()
tool=tree/'apple/tool'
def reset():
    assert (source/'apple/tool/src/build/prebuilt.rs').exists() and source!=tree
    if tree.is_dir() and not (tree/'.prebuilt-copy').exists(): raise RuntimeError('unexpected scratch tree')
    if not tree.is_dir():
        shutil.copytree(source,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
        (tree/'.prebuilt-copy').write_text(os.environ['EXACT3_PIN'])
    assert (tree/'.prebuilt-copy').read_text()==os.environ['EXACT3_PIN']
    if not (tree/'.git').exists():
        subprocess.run(['git','init','-q'],cwd=tree,check=True)
        subprocess.run(['git','add','-f','apple/images'],cwd=tree,check=True)
    for name in ['prebuilt.rs','dev_host.rs','prebuilt_local.rs','publication.rs']:
        dst=tool/'src/build'/name
        shutil.copyfile(source/'apple/tool/src/build'/name,dst)
    assert not (source/'apple/tool/build.rs').exists()
    (tool/'build.rs').unlink(missing_ok=True)
def harvest(w):
    reset()
    path=tool/'src/build/prebuilt.rs'
    with path.open('a') as f:
        f.write('\n'+Path('oracle/resident.rs').read_text().replace('REPLACE_STAGES',str(tool/'tests/resident/stages.rs')))
    cmd=['cargo','test','--offline','--locked','-p','exact-apple-tool','--lib','harvest_prebuilt_cases','--','--test-threads=1']
    output=w/'rows.tsv'
    output.unlink(missing_ok=True)
    subprocess.run(cmd,cwd=tree,check=True,env=dict(os.environ,PREBUILT_ROWS=str(output)))
    return output.read_bytes()
if __name__=='__main__':
    harvest(Path(os.environ['TMPDIR']))
