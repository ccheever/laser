"""Negative controls for each binding, using a completed release ABI directory."""
from pathlib import Path
import json, os, re, subprocess as sp, sys, tempfile
import contacts, native, runtime, workspace

PROBES={'limits':'limits.txt','clock':'forecast.txt','endpoints':'endpoints.txt'}

def binaries(work):
    game=workspace.prepare(work)
    workspace.review(game,'adapter')
    src=game/'mount/src'
    needed=runtime.instrument(src)
    api=src/'api.rs'
    # An inert answer must precede both the K call and its completion marker.
    def bypass(m):
        name=m[1]
        val={'gm_step':'4','gm_channel':'1','gm_wait':'5','gm_offer':'1'}.get(name,'Default::default()')
        return m[0]+f'    if std::env::var("GM_SKIP").as_deref()==Ok("{name}") {{return Ok({val})}}\n'
    code,n=re.subn(r'^pub fn (gm_\w+|gh_pixels)\([^\n]+\{\n',bypass,api.read_text(),flags=re.M)
    assert n==len(needed)
    api.write_text(code)
    stock=Path(os.environ['RUST_TREE'])/'game'
    messages=sp.check_output(['cargo','build','--offline','--locked','--message-format=json',
                              '-p','exact-game-mount'],cwd=stock,text=True)
    flags=contacts.dependencies(native.artifact_flags(messages))+['-Lnative='+str(work)]
    lib=work/'libexact_game_mount.rlib'
    rustc=['rustc','--edition=2021',*flags]
    sp.run([*rustc,'--crate-name','exact_game_mount','--crate-type=rlib',src/'lib.rs','-o',lib],check=True)
    files=dict(limits=Path('oracle/limits.rs'),endpoints=Path('oracle/endpoints.rs'),
               clock=Path('oracle/forecast.rs'),unit=src/'lib.rs',drive=game/'mount/tests/drive.rs',
               forecast=game/'mount/tests/forecast.rs')
    for tag,path in files.items():
        cmd=[*rustc,'-lstatic=mount','-o',work/tag]
        if tag!='unit': cmd+=['--extern','exact_game_mount='+str(lib)]
        if tag not in PROBES: cmd+=['--test']
        sp.run([*cmd,path],check=True)
    return needed,files

def run(work,tag,skip=''):
    d=work/('skip-'+(skip or tag))
    (d/'calls').mkdir(parents=True)
    cmd=[work/tag]
    if tag=='reader':
        cmd=[work/'drive','--exact','scheduling::the_unread_record_is_replaced_and_its_wake_coalesces']
    elif tag not in PROBES:
        cmd+=['--test-threads=1']
    env=dict(os.environ,GM_SKIP=skip,GM_CALLS=str(d/'calls'))
    with (d/'errors').open('wb') as err:
        p=sp.run(cmd,env=env,cwd=d,stdout=sp.PIPE,stderr=err,timeout=180)
    (d/'out').write_bytes(p.stdout)
    return d,p

def check(work):
    needed,files=binaries(work)
    outcomes={}
    for tag in [*files,'reader']:
        plain,control=run(work,tag)
        control.check_returncode()
        if tag in PROBES: assert control.stdout==Path('oracle',PROBES[tag]).read_bytes()
        if tag=='reader': assert b'1 passed' in control.stdout
        expected={p.name for p in (plain/'calls').iterdir()}
        runtime.check(plain,expected)
        for name in sorted(expected-set(outcomes)):
            # Select a case with an observable use, even when an earlier
            # driver only initialized the state or discarded the answer.
            target={'gm_cap':'clock','gm_record':'reader','gm_completion':'endpoints','gm_bound':'unit'}
            if name in target and tag!=target[name]: continue
            d,p=run(work,tag,name)
            assert not (d/'calls'/name).exists()
            try:
                runtime.check(d,expected)
            except AssertionError as e:
                assert name in e.args[0][1]
            else:
                raise AssertionError('call audit accepted bypass of '+name)
            effect='test failed' if p.returncode else 'output changed' if tag in PROBES and p.stdout!=control.stdout else 'call audit only'
            outcomes[name]=[tag,effect]
            print(name,tag,effect,flush=True)
    assert set(outcomes)==needed,needed-set(outcomes)
    assert all(effect!='call audit only' for tag,effect in outcomes.values()),outcomes
    return outcomes

if __name__=='__main__':
    abi=Path(sys.argv[1]).resolve()
    work=Path(tempfile.mkdtemp(prefix='skip-',dir=abi))
    (work/'abi').symlink_to(abi/'abi')
    (work/'libmount.a').symlink_to(abi/'libmount.a')
    print(work,flush=True)
    results=check(work)
    (work/'results.json').write_text(json.dumps(results,indent=2,sort_keys=True)+'\n')
    print(len(results),'skipped entries rejected')
