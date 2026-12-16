"""The two stages run from kmutate's copy. No Rust build in either stage."""
import os,sys,subprocess,re,hashlib,signal
from pathlib import Path
from join_wn import root,lower,library
import probe as abi

src=root/'oracle'
def digest(b):
    return hashlib.sha256(b).hexdigest()

def prepare(work,laser,source):
    types=(lower/'types.lsrk').read_bytes()
    key=digest(source.encode()+types+Path(laser).read_bytes()+(src/'probe.py').read_bytes())
    cache=work/key
    cache.mkdir(exist_ok=True,parents=True)
    os.chdir(cache)
    if not (cache/'probe.so').is_file():
        (cache/'nav.lsrk').write_text(source)
        (cache/'types.lsrk').write_bytes(types)
        with (cache/'build.log').open('wb') as log:
            subprocess.run([laser,'build','nav.lsrk','--dev','--lean','--emit-abi','abi',
                '--static-lib','libnav.a'],stdout=log,stderr=subprocess.STDOUT,check=True)
        abi.compile_probe()
    return key

def guard_tests():
    body=(src/'tests.lsrk').read_text()
    return body[body.index('pub fn test_cl_wn_invalid'):].replace('pub fn test_', '@export_abi\npub fn test_')

def run(work,laser,source,raw,guards=False):
    extra=guard_tests() if guards else ''
    key=prepare(work,laser,source+'\n'+extra)
    signal.alarm(90)
    try:
        abi.replay(raw)
        if guards:
            c=abi.c
            module=c.CDLL(str(Path('probe.so').resolve()))
            for name in re.findall(r'pub fn (test_cl_wn_\w+)',extra):
                result=c.c_bool()
                status=getattr(module,'laser_'+name)(c.byref(result))
                if status or not result.value:
                    sys.exit(f'{name} failed ({status})')
    except SystemExit as e:
        if 'WN_FAILURES' in os.environ:
            (Path(os.environ['WN_FAILURES'])/key).write_text(str(e))
        raise
    finally:
        signal.alarm(0)

if __name__=='__main__':
    work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'wn-mutations'
    name=Path(os.environ['WN_MUTANT_FILE']).stem
    raw=(src/'vectors.tsv').read_text()
    if sys.argv[1]=='focused':
        ops=dict(launch=(7,8),tabs=(1,2),navigation_back=(3,),nested_header=(4,5,6),
            header_bar=(5,),title=(5,),routeless_header=(6,7,8,9,10),
            root_replace=(9,10),router_actions=(10,),screens=(9,11),screen_walk=(9,))
        if name in ops:
            raw=''.join(s for s in raw.splitlines(True) if int(s.split('\t',1)[0]) in ops[name])
    else:
        raw+=(src/'stock.tsv').read_text()
    assert raw
    run(work,os.environ['LASER'],library(),raw,name in ('tree','launch','entry'))
