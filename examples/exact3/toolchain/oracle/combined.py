"""Run the independent group checks in dependency order, then the linked graph."""
import json,hashlib,os,subprocess,sys,shutil,traceback
from pathlib import Path
from source import plan,groups
from records import probe
from preflight import validate
from scope import scope,check_receipt,seam_table,mirrored,mirror_path,group_receipt

root=Path.cwd()
work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'xtc'
mode=sys.argv[1] if len(sys.argv)>1 else 'full'
assert mode in ('full','joined')
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
out={'compiler':os.getenv('K_PIN') or os.environ['LASER_PIN'],'rust':os.environ['EXACT3_PIN'],
     'types_sha256':sha(root/'types.lsrk'),'base':{},'groups':{},'failures':[]}

def tool_hashes():
    # A coordinated deployment can change the binary behind a stable path
    # while the group checks run. Never combine observations across builds.
    return {key:sha(Path(shutil.which(os.environ[key])))
            for key in ('LASER','LASER_LEAN_CHECK')}

def check_tools():
    if tool_hashes()!=out['tools_sha256']:
        raise RuntimeError('compiler or Lean checker changed during check, rerun with the new pin')

def check_base():
    snapshots=sorted((root.parent/'base/snapshot').glob('[0-9][0-9][0-9]'))
    assert snapshots,'missing published base snapshots'
    for p in sorted((root/'vendor').rglob('*.lsrk')):
        if 'base' not in p.relative_to(root).parts:continue
        same=[s.name for s in snapshots if (s/p.name).is_file() and sha(s/p.name)==sha(p)]
        rel=str(p.relative_to(root))
        out['base'][rel]=same
        print(rel,'same as',','.join(same) or 'none',flush=True)
        if snapshots[-1].name not in same:out['failures'].append('stale or modified '+rel)

def invoke(label,argv,cwd,entry):
    log=work/(label+'.log')
    entry['command']=' '.join(map(str,argv)).replace(sys.executable,'python3').replace(str(root),'$CRATE')
    with log.open('w') as stream:
        result=subprocess.run(argv,cwd=cwd,stdout=stream,stderr=subprocess.STDOUT)
    entry['exit']=result.returncode
    tail=log.read_text(errors='replace')[-1450:]
    if result.returncode:
        entry['tail']=tail.replace(str(work),'$WORK').replace(str(root),'$CRATE')
        out['failures'].append(label)
    print(label,result.returncode,tail[-600:],flush=True)

def main():
    out['tools_sha256']=tool_hashes()
    check_base()
    counts={}
    try:
        scope(root,Path(os.environ['RUST_TREE']))
        out['seams']=seam_table(root)
    except (OSError,AssertionError,KeyError,ValueError) as exc:
        print('Coverage preflight failed',exc,flush=True)
        out['failures'].append('coverage preflight')
    try:
        from sweep_inputs import verify
        out['pinned_samples']=verify(root)
        counts=validate(root)
        print('Unambiguous mutation targets',sum(counts.values()),flush=True)
    except (OSError,AssertionError,ValueError) as exc:
        # Keep running each independent check so all failures are visible.
        print('Mutation preflight failed',exc,flush=True)
        out['failures'].append('mutation preflight')
    # On Darwin invoking the system python can supply a default SDKROOT
    # that the bundled linker cannot read. Use the same CLT stubs in each
    # child as in the direct check.
    if sys.platform=='darwin' and not os.environ.get('XTC_SDK'):
        from sdk import sdk
        selected=sdk()
        if selected:
            os.environ['SDKROOT']=os.environ['XTC_SDK']=str(selected)
    out['records']=probe(root,work/'records')
    shared=out['shared']={}
    invoke('shared',['./shared/check.sh'],root,shared)
    if not shared['exit']:
        shared['evidence_sha256']=sha(root/'shared/evidence.json')
    for row in groups(root):
        check_tools()
        name=row['group']
        group=root/name
        item=out['groups'][name]={'state':row['state'],'landed':group.is_dir()}
        if not item['landed']:
            out['failures'].append(name+' missing group')
            continue
        # A bad recipe must fail the joined graph without suppressing
        # independent checks for this group or later groups.
        try:
            files=plan(root,{name})[name]
            item['sources']={str(p.relative_to(root)):sha(p) for p in files}
        except (OSError,ValueError) as exc:
            item['recipe_error']=str(exc)
            out['failures'].append(name+' build order')
        if not (group/'check.sh').is_file():
            out['failures'].append(name+' missing check.sh')
            continue
        # Foreign group checks may rewrite their evidence. Use a disposable copy.
        if mirrored(row):
            mirror=mirror_path(work,name)
            if mirror.exists():shutil.rmtree(mirror)
            shutil.copytree(root,mirror,symlinks=True)
            for dep in ('base','filesystem','trust','grants','data'):
                link=mirror.parent/dep
                if not link.exists():link.symlink_to(root.parent/dep,target_is_directory=True)
            group=mirror/name
            if name=='transport' and os.getenv('XTC_REFRESH_SEEDS'):
                # This group has its own receipt ahead of the shared cache.
                # Leave the owner's copy intact, forcing both stages in scratch.
                (group/'oracle/seed-receipt.json').unlink(missing_ok=True)
        try:
            file=group_receipt(group,work)
            before=file.stat().st_mtime_ns if file.is_file() else None
            invoke('group-'+name,['./check.sh'],group,item)
            if item['exit'] and file.is_file() and file.stat().st_mtime_ns!=before:
                # A group may pass its own differential and fail the joined
                # Rust audit. Preserve the failed receipt and its exit status.
                item['failed_evidence_sha256']=sha(file)
                item['coverage_sha256']=sha(group/'coverage.csv')
            if item['exit']==0:
                item['evidence_sha256']=check_receipt(group,before,out['compiler'],out['rust'],counts.get(name),file)
                item['coverage_sha256']=sha(group/'coverage.csv')
        except (OSError,KeyError,ValueError,TypeError) as exc:
            print('Group check failed',name,exc,flush=True)
            item['error']=str(exc)
            out['failures'].append('group-'+name)
    check_tools()
    out['joint']={}
    # Avoid crediting a stale source or answer hash on preflight errors.
    before=(root/'evidence.json').stat().st_mtime_ns if (root/'evidence.json').is_file() else None
    (work/'xtc.lsrk').unlink(missing_ok=True)
    invoke('joined',[sys.executable,'-B','oracle/check.py','build' if mode=='joined' else 'full'],root,out['joint'])
    check_tools()
    if (work/'xtc.lsrk').is_file():out['joint']['source_sha256']=sha(work/'xtc.lsrk')
    if mode=='full' and (root/'evidence.json').is_file() and (root/'evidence.json').stat().st_mtime_ns!=before:
        out['joint']['evidence_sha256']=sha(root/'evidence.json')

try:
    main()
except Exception as error:
    traceback.print_exc()
    out['failures'].append(str(error)[-1200:])
out['passed']=not out['failures']
file=root/'combined.json' if mode=='full' else work/'joined.json'
data=json.dumps(out,indent=2)
for key,value in [('CARGO_TARGET_DIR','$CARGO_TARGET_DIR'),('RUST_TREE','$RUST_TREE'),('LANE_ROOT','$LANE_ROOT')]:
    if os.getenv(key):data=data.replace(os.environ[key],value)
file.write_text(data+'\n')
sys.exit(0 if out['passed'] else 1)
