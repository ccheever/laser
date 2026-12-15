"""Validate Git reads and Cargo text from the pinned build script."""
from pathlib import Path
import json,os,subprocess


def part(text):
    raw=(text or '').encode()
    return bytes([int(text is not None)])+len(raw).to_bytes(4,'little')+raw


def capture_metadata(script,work):
    # This isolated directory holds a minimal read-only HEAD fixture.
    from tables import fixtures
    root=work/'revision-case'
    (root/'tables').mkdir(parents=True,exist_ok=True)
    (root/'tables/operations.toml').write_bytes(next(data for name,data,_ in fixtures(b'') if name=='minimum'))
    result=[]
    pin=os.environ['EXACT3_PIN']
    git=root/'.git'
    for case in ('absent','msvc','gnu','attached','detached'):
        env=dict(os.environ,CARGO_MANIFEST_DIR=str(root),OUT_DIR=str(root),GIT_CEILING_DIRECTORIES=str(work))
        for key in ('GIT_DIR','GIT_WORK_TREE','CARGO_CFG_UNIX','CARGO_CFG_TARGET_ENV','CARGO_CFG_WINDOWS'):
            env.pop(key,None)
        windows=case in ('msvc','gnu')
        if windows: env.update(CARGO_CFG_WINDOWS='1',CARGO_CFG_TARGET_ENV=case)
        else: env['CARGO_CFG_UNIX']='1'
        log=part(None)
        if case in ('attached','detached'):
            if case=='attached':
                (git/'refs/heads').mkdir(parents=True)
                (git/'objects').mkdir()
                (git/'refs/heads/sample').write_text(pin+'\n')
                (git/'HEAD').write_text('ref: refs/heads/sample\n')
                branch='refs/heads/sample\n'
            else:
                (git/'HEAD').write_text(pin+'\n')
                branch=None
            log=part(pin+'\n')+part(branch)
            for path,exists in [('HEAD',True),('packed-refs',False),('refs/heads/sample',True)]:
                if not branch and path.startswith('refs/'):continue
                log+=part('ROOT/.git/'+path+'\n')+part('' if exists else None)
        p=subprocess.run([script],cwd=root,env=env,capture_output=True,check=True)
        assert not p.stderr
        output=p.stdout.decode().replace(str(root),'ROOT')
        assert (pin in output)==(case in ('attached','detached')),output
        result.append([case,windows,case=='msvc',list(log),output])
    (work/'metadata.json').write_text(json.dumps(result)+'\n')
    for path in [git/'refs/heads/sample',git/'HEAD']:
        path.unlink()
    for path in [git/'refs/heads',git/'refs',git/'objects',git]:
        path.rmdir()


def metadata(oracle):
    from replay import lit
    tests=[]
    for i,(_,windows,msvc,log,output) in enumerate(json.loads((oracle/'metadata.json').read_text())):
        want=bytes(4)+output.encode()
        tests.append(f"""pub fn test_xcli_revision_{i}() -> bool:
	facets fuel
	var dst: FixedArray[u8, {len(want)}]=fixed_new()
	let n=xcli_metadata(root: b"ROOT", windows: {str(windows).lower()}, msvc: {str(msvc).lower()}, log: {lit(log)}, edit dst: dst.as_mut_slice())
	return n=={len(want)} and dst.as_slice().eq_at(0,{lit(want)})
""")
    return '\n'.join(tests)
