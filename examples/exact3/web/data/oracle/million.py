"""Second kmutate stage. Rebuild the joined library from the edited copy."""
import json,os,sys,subprocess,shutil
from pathlib import Path
import assemble,limits


def compare(target):
    original=Path(os.environ['WEB_ORIGINAL'])
    shared=Path(os.environ['WEB_SHARED'])
    audit=Path(os.environ['TMPDIR'])
    tree=audit/'generated'
    tree.mkdir(exist_ok=True)
    linked=tree/'linked'
    if not (audit.parent/'linked').is_dir():
        from harvest import prepare
        prepare(audit.parent,Path(os.environ['RUST_TREE']))
    if not linked.exists(): linked.symlink_to(audit.parent/'linked',target_is_directory=True)
    # The join expects its group directories next to data. The other
    # groups are read-only. Copy just this group's join inputs.
    web=tree/'web'
    web.mkdir(exist_ok=True)
    for path in shared.iterdir():
        if path.name!='data' and not (web/path.name).exists():
            (web/path.name).symlink_to(path)
    group=web/'data'
    group.mkdir(exist_ok=True)
    # The join checks that ordered inputs resolve under the group.
    if (group/'vendor').exists(): shutil.rmtree(group/'vendor')
    shutil.copytree(shared/'data/vendor',group/'vendor')
    for path in [Path('order'),*Path('.').glob('*.lsrk')]:
        shutil.copyfile(path,group/path.name)
    cwd=Path.cwd()
    try:
        os.chdir(group)
        src=assemble.stage(tree,{})
    finally:
        os.chdir(cwd)
    subprocess.run([os.environ['LASER'],'build',src,'--release','--lean',
                    '--static-lib',tree/'libwebdata.a','--emit-abi',tree],check=True)
    # Only an actual differing answer counts as a refusal. A failed build
    # or an invalid comparison remains a harness error.
    original_lines=original.read_text().splitlines()
    changes=[[i,line.strip()] for i,line in enumerate(target.read_text().splitlines(),1)
             if i>len(original_lines) or line!=original_lines[i-1]]
    event={'changes':changes}
    try:
        limits.compare(tree,Path(os.environ['RUST_TREE']))
    except limits.Difference:
        event.update(result='refused',failed_tests=['generated Rust comparison'])
    else:
        result=json.loads((tree/'limits.json').read_text())
        event.update(result='SURVIVED',generated=result['generated'],matched=result['matched'])
    with Path(os.environ['WEB_AUDIT_LOG']).with_suffix('.generated').open('a') as f:
        print(json.dumps(event),file=f)
    return event['result']=='SURVIVED'


if __name__=='__main__':
    sys.exit(0 if compare(Path(sys.argv[1])) else 1)
