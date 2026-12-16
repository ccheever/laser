"""Gate the K call within each method, excluding setup and result conversion."""
import os
from pathlib import Path
import re
import subprocess
import sys

def entries(root):
    # Direct projections and argument/result packing have no K operation.
    pack={'InstanceKey::new','Reads::new','Reads::finish','Capability::info'}
    for kind in ['Capability','CapabilityInfo']:
        pack.update(kind+'::'+field for field in ['ticket','session','generation','owner','kind'])
    names=set()
    for file in ('fixtures','protocol','engine','wire'):
        src=(root/'model/src'/f'{file}.rs').read_text()
        for block in re.finditer(r"^impl(?:<[^>]+>)? (?:([A-Za-z]+) for )?(\w+)[^\n]*\{(.*?)^\}",src,re.M|re.S):
            trait,owner,body=block.groups()
            if owner=='Rows':continue
            for public,name in re.findall(r'^[ \t]*(pub )?fn (\w+)\(',body,re.M):
                if public or trait:
                    names.add(owner+'::'+name)
        if file=='wire':
            names.update(re.findall(r'^pub fn (\w+)\(',src,re.M))
    assert pack<=names,pack-names
    return names-pack

def trace(events):
    calls={}
    active=None
    ordinal=0
    for row in events.decode().splitlines():
        if row.startswith('begin '):
            _,active,target=row.split()
            assert active not in calls
            calls[active]=None
        elif row.startswith('end '):
            assert active==row.split()[1]
            active=None
        elif row.startswith('used '):
            ordinal+=1
            if active and row=='used '+target and calls[active] is None:
                calls[active]=(target,ordinal)
    assert active is None
    return calls

def check(root,s,env,cargo):
    reference=(s/'reference-methods.log').read_bytes()
    answers={line.split(' ',1)[0]:line for line in reference.decode().splitlines()}
    expected=entries(root)
    assert expected==answers.keys(),expected.symmetric_difference(answers)
    binary=s/'method-check'
    def build(build_env,artifacts='skip-artifacts'):
        subprocess.run([sys.executable,'oracle/link.py',s/artifacts,'oracle/adapter/methods.rs',
                        binary,s/'model.o',s/'packed.o'],env=build_env,check=True)
    def run():
        p=subprocess.run([binary],env=env,capture_output=True,check=True)
        assert p.stdout==reference
        seen=trace(p.stderr)
        assert seen.keys()==expected
        return {name for name,call in seen.items() if not call}
    build(env)
    control=subprocess.run([binary],env=env,capture_output=True,check=True)
    assert control.stdout==reference
    calls=trace(control.stderr)
    assert calls.keys()==expected and all(calls.values()),calls
    # Skip just the selected call, even when the same mode is used for
    # setup, another method, or the later observation of an opaque value.
    for name,(target,index) in calls.items():
        p=subprocess.run([binary],env=dict(env,MODEL_SKIP_AT=str(index)),capture_output=True,timeout=60)
        assert ('skipped '+target+'\n').encode() in p.stderr,name
        assert p.returncode in (0,101) and p.stdout!=reference,(name,p.returncode,p.stderr[-240:])
        print('refused method skip',name,flush=True)
    # Each control above also has a separately compiled equal-output bypass.
    # Return the actual Rust line for just this probe instead of invoking it.
    for name in sorted(expected):
        build(dict(env,MODEL_RETURN_RUST=name,MODEL_ANSWER=answers[name]))
        assert run()=={name},name
        print('refused method replay',name,flush=True)

    # Reproduce both original-body substitutions inside the adapter itself.
    for fault,file,method,name in [('AF1','protocol','delivered','Verdict::delivered'),
                                   ('AF2','fixtures','from_id','Fixture::from_id')]:
        path=root/'model/src'/f'{file}.rs'
        before=path.read_text()
        original=(Path(os.environ['R'])/'src'/path.name).read_text()
        start=original.index('    pub ',original.rindex('\n',0,original.index('fn '+method+'(')))
        body=original[start:original.index('\n    }',start)+6]
        a=before.index('    pub fn '+method+'(')
        b=before.index('}',before.index('{',a))+1
        try:
            path.write_text(before[:a]+body+before[b:])
            with (s/'af-artifacts').open('w') as manifest:
                subprocess.run(cargo,cwd=root,env=env,stdout=manifest,check=True)
            build(env,'af-artifacts')
            assert run()=={name},fault
            print('refused original',fault,name,flush=True)
        finally:
            path.write_text(before)
