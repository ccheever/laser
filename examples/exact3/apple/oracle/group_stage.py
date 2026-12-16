"""Stage a group with the exact published provider release it consumed."""
import hashlib,json,shutil
from pathlib import Path

pins=json.loads(Path(__file__).with_name('provider-pins.json').read_text())

def archive_paths(pin):
    # Multi-archive groups can lose an entire owner and still link.
    # Check the independent build plan against each producer's manifest.
    def libs(folder,*names):
        return [f'{folder}/lib{name}.a' for name in names]
    gestures='apple-gestures/'+pin
    return {
        'lead':libs('apple-check','apple','names','admit'),
        'snapshot':libs('apple-snapshot','shot','branches'),
        'gestures':libs(gestures,'gestures')+libs(gestures+'/motion/abi','motion'),
        'text':libs('apple-unit-text','apple_text','flow','fonts','appletexttier','bucket','styled'),
        'canvas':libs('apple-unit-canvas','apple_canvas','apple_canvas_worker'),
        'calls':libs('apple-unit-calls','apple_calls'),
        'window':libs('apple-unit-window','apple_window')+libs('apple-unit-window/control','apple_control'),
        'session':libs('apple-unit-session','apple_session'),
        'contracts':libs('apple-unit-contracts','apple_contracts'),
    }

def check_archives(groups,pin):
    expected=archive_paths(pin)
    if groups.keys()!=expected.keys():
        raise ValueError(f'Unexpected group inventory: {sorted(groups.keys() ^ expected.keys())}')
    for name,paths in expected.items():
        actual=groups[name].get('archives',[])
        if sorted(actual)!=sorted(paths):
            raise ValueError(f'{name} archives: expected {paths}, got {actual}')

def check(group,rel,copy,current):
    data=copy.read_bytes()
    if data==current.read_bytes(): return False
    digest=pins['groups'].get(group,{}).get(str(rel))
    if not digest or digest!=hashlib.sha256(data).hexdigest():
        raise ValueError(f'Unrecognized {group} provider {rel}')
    print('Published provider',group,rel,pins['revisions'][group][:10],flush=True)
    return True

def project(root,work,name):
    # A group check may regenerate evidence. Keep each other writer's
    # checkout immutable. Mirror the path and expose sibling providers.
    clone=work/'clone'
    if clone.exists(): shutil.rmtree(clone)
    here=clone
    for origin,part in [(root.parents[2],'examples'),(root.parents[1],'exact3'),(root.parent,'apple'),(root,name)]:
        here.mkdir(exist_ok=True)
        for item in origin.iterdir():
            peer=here/item.name
            if item.name not in {part,'.git'} and not peer.exists() and not peer.is_symlink():
                peer.symlink_to(item,target_is_directory=item.is_dir())
        here=here/part
        if here.is_symlink(): here.unlink()
    if here.exists(): shutil.rmtree(here)
    shutil.copytree(root/name,here,symlinks=True)
    # Materialize only the paths that moved since the provider release.
    # Never write through one of the links back to the checkout.
    for filename in pins['groups'].get(name,{}):
        rel=Path(filename)
        copy=here/'vendor'/rel
        if check(name,rel,copy,root.parent/rel):
            dest=here.parent.parent
            for part in rel.parts[:-1]:
                dest=dest/part
                if dest.is_symlink():
                    source=dest.resolve()
                    dest.unlink()
                    dest.mkdir()
                    for path in source.iterdir():
                        (dest/path.name).symlink_to(path,target_is_directory=path.is_dir())
            path=dest/rel.name
            if not path.is_symlink():raise RuntimeError(f'expected a scratch link for {path}')
            path.unlink()
            shutil.copyfile(copy,path)
    return here

if __name__=='__main__':
    # Replay the real manifests without running a build or changing its outputs.
    from copy import deepcopy
    report=json.loads((Path(__file__).resolve().parents[1]/'combined-evidence.json').read_text())
    groups=report['groups']
    pin=report['compiler']
    check_archives(groups,pin)
    refused=0
    for group,entry in groups.items():
        for index,path in enumerate(entry['archives']):
            for replacement in ([],[path,path],['other/'+Path(path).name]):
                changed=deepcopy(groups)
                changed[group]['archives'][index:index+1]=replacement
                try: check_archives(changed,pin)
                except ValueError: refused+=1
                else: raise RuntimeError(f'Accepted {group} change: {path} to {replacement}')
    print(f'Accepted the complete inventory and rejected {refused} archive changes')
