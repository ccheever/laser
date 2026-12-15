"""Run each seeded K fault in an isolated copy. Only answer mismatches count."""
from pathlib import Path
import os, subprocess, sys, hashlib, json
from join_wn import root,lower,library

def probe(work,laser,raw,source):
    import probe as abi
    # Each kmutate invocation also checks an unchanged tree. Reuse just the
    # native binary for identical inputs, running all comparisons every time.
    key=hashlib.sha256(source.encode()+(lower/'types.lsrk').read_bytes()+Path(laser).read_bytes()).hexdigest()
    cache=work/key
    if not (cache/'probe.so').exists():
        cache.mkdir(exist_ok=True)
        os.chdir(cache)
        (cache/'nav.lsrk').write_text(source)
        (cache/'types.lsrk').write_bytes((lower/'types.lsrk').read_bytes())
        p=subprocess.run([laser,'build','nav.lsrk','--dev','--lean','--emit-abi','abi','--static-lib','libnav.a'],stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        (cache/'build.log').write_bytes(p.stdout)
        p.check_returncode()
        abi.compile_probe()
    os.chdir(cache)
    try: abi.replay(raw)
    except SystemExit:
        (work/'refused').write_text(key)
        raise

def mutations(work):
    result=[]
    env=dict(os.environ,WN_LOWER=str(lower),TMPDIR=str(work))
    marker=work.parent/'wn-mutations/refused'
    for path in sorted(root.glob('*.lsrk')):
        output=work/(path.stem+'.tsv')
        seed=1
        marker.unlink(missing_ok=True)
        cmd=['kmutate',path.name,'--root','.','--run','if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/check.py probe','--max','1','--seed',str(seed),'--timeout','1800','--out',str(output)]
        print(' '.join(cmd),flush=True)
        p=subprocess.run(cmd,cwd=root,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        (work/(path.stem+'.mutation.log')).write_text(p.stdout)
        print(p.stdout[-500:],flush=True)
        result.append(dict(file=path.name,seed=seed,refused=marker.exists(),log=output.read_text() if output.exists() else '',status=p.returncode))
    (work/'mutations.json').write_text(json.dumps(result,indent=2))
    assert all(r['refused'] for r in result)
    return result
