"""Run each seeded K fault in an isolated copy. Only answer mismatches count."""
from pathlib import Path
import os, subprocess, sys, hashlib, json
from join_wn import root,lower,library

def probe(work,laser,raw,source,damaged=None):
    import probe as abi
    # Each kmutate invocation also checks an unchanged tree. Reuse just the
    # native binary for identical inputs, running all comparisons every time.
    key=hashlib.sha256(source.encode()+(lower/'types.lsrk').read_bytes()+Path(laser).read_bytes()).hexdigest()
    cache=work/key
    if not (cache/'probe.so').exists():
        cache.mkdir(exist_ok=True,parents=True)
        os.chdir(cache)
        (cache/'nav.lsrk').write_text(source)
        (cache/'types.lsrk').write_bytes((lower/'types.lsrk').read_bytes())
        p=subprocess.run([laser,'build','nav.lsrk','--dev','--lean','--emit-abi','abi','--static-lib','libnav.a'],stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        (cache/'build.log').write_bytes(p.stdout)
        p.check_returncode()
        abi.compile_probe()
    os.chdir(cache)
    try:
        abi.replay(raw,damaged)
        if os.environ.get('WN_MUTANT_FILE')=='tree.lsrk':
            check_route_links(abi)
    except SystemExit:
        (work/'refused').write_text(key)
        raise

def check_route_links(abi):
    # The tag value can occur in a payload word. Only an aligned row
    # of the right kind is a valid route reply.
    c=abi.c
    native=c.CDLL(str(Path('probe.so').resolve())).laser_cl_warnings_navigation
    words=(c.c_uint32*36)()
    words[12],words[13]=30,24
    words[24],words[25],words[31]=78,36,78
    buf=c.create_string_buffer(1)
    empty=abi.Loan(c.addressof(buf),0)
    for link,expected in ((24,0),(31,0xfffffffe),(12,0xfffffffe),(36,0xfffffffe)):
        words[17]=link
        result=c.c_uint32()
        status=native(abi.Loan(c.addressof(words),len(words)),empty,11,empty,empty,c.byref(result))
        if status or result.value!=expected:
            sys.exit(f'route reply {link} returned {status}/{result.value}, expected 0/{expected}')

def mutations(work,reuse=False):
    digest=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
    src=root/'oracle'
    old=json.loads((src/'mutations.json').read_text())
    reuse=reuse and all(digest(src/name)==old[key] for name,key in (
        ('vectors.tsv','vectors'),('stock.tsv','stock'),('probe.py','probe')))
    result=[]
    env=dict(os.environ,WN_LOWER=str(lower),TMPDIR=str(work))
    marker=work.parent/'wn-mutations/refused'
    for path in sorted(root.glob('*.lsrk')):
        previous=old['results'].get(path.name,{})
        if reuse and digest(path)==previous.get('sha256'):
            result.append(dict(previous['result'],retained=True,laser=old['laser'],sha256=digest(path)))
            continue
        env['WN_MUTANT_FILE']=path.name
        output=work/(path.stem+'.tsv')
        seed=1
        marker.unlink(missing_ok=True)
        cmd=['kmutate',path.name,'--root','.','--run','python3 -B oracle/check.py probe','--max','1','--seed',str(seed),'--timeout','1800','--out',str(output)]
        print(' '.join(cmd),flush=True)
        p=subprocess.run(cmd,cwd=root,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        (work/(path.stem+'.mutation.log')).write_text(p.stdout)
        print(p.stdout[-500:],flush=True)
        result.append(dict(retained=False,laser=env["K_PIN"],sha256=digest(path),file=path.name,seed=seed,refused=marker.exists(),log=output.read_text() if output.exists() else '',status=p.returncode))
    (work/'mutations.json').write_text(json.dumps(result,indent=2))
    assert result and all(r['refused'] and r['status']==0 and '\trefused\t' in r['log'] for r in result)
    return result

def diagnostic_faults(work,laser,raw,source):
    import re
    damaged={}
    original=source
    for path in sorted(root.glob('*.lsrk')):
        for key in re.findall(r'b"((?:lower|warn)-[a-z-]+)"',path.read_text()):
            token='b"'+key+'"'
            # Foundation may also name the ID in its ranking table.
            assert path.read_text().count(token)==1
            offset=original.index(path.read_text().expandtabs(2).strip())
            pos=source.index(token,offset)+2
            source=source[:pos]+'_'+source[pos+1:]
            damaged[key]=0
    before=Path.cwd()
    try:
        probe(work.parent/'wn-mutations',laser,raw,source,damaged)
    finally:
        os.chdir(before)
    assert len(damaged)==15 and all(damaged.values()),damaged
    (work/'diagnostics.json').write_text(json.dumps(damaged,indent=2))
    print('observed diagnostic ID faults',damaged,flush=True)
    return damaged
