"""Direct replay of the two timing cases using the lowerer's selection code."""
from pathlib import Path
from direct import library
import re,os,shutil,hashlib

def build(w,run):
    modules=[]
    for file in ('reach.lsrk','snapshot.lsrk'):
        path=Path('vendor/anatomy')/file
        assert path.read_bytes()==(Path('../../lower/anatomy')/file).read_bytes()
        modules.append(path.read_text())
    (w/'chains.lsrk').write_text('\n'.join(modules))
    run(1,os.environ['LASER'],'build','chains.lsrk','--release','--lean','--emit-abi','chain_abi','--static-lib','libchains.a')

def replay(w,rust,run,report):
    source=(rust/'tests/it/forma_serve_slots.rs').read_text()
    def item(begin):
        a=source.index(begin)
        return source[a:source.index('\n}',a)+2]+'\n'
    names=['the_slot_check_is_cheap','the_slot_check_alone_is_under_ten_milliseconds_on_a_clone_sized_design']
    selected=item('fn app(')+next(l for l in source.splitlines() if l.startswith('const DESIGN:'))+'\n'
    selected+=''.join(item('#[test]\nfn '+name+'()') for name in names)
    # Keep the original relative include_str! and the full test bodies.
    local=w/'direct_slots'
    it=local/'contract/cli/tests/it'
    fixtures=local/'forma/tests/fmt'
    it.mkdir(exist_ok=True,parents=True)
    fixtures.mkdir(exist_ok=True,parents=True)
    shutil.copy(rust/'../../forma/tests/fmt/bluesky-clone.forma',fixtures)
    (it/'forma_serve_slots.rs').write_text(selected)
    shutil.copy('oracle/slots.rs',w)
    callers=hashlib.sha256((w/'slots.rs').read_bytes()).hexdigest()
    assert callers==Path('oracle/slots.sha256').read_text().strip()
    cfg=['rustc','--edition=2021','-O','@link.rsp','--extern','exact_forma='+library(w,'exact-forma'),
         '--extern','lower='+library(w,'contract-lower'),'slots.rs','-L','.','-lstatic=chains']
    run(2,*cfg,'--test','-o','slot_tests')
    result=run(2,'./slot_tests','--test-threads=1','--show-output')
    print(result)
    passed=re.findall(r'^test (\w+) \.\.\. ok',result,re.M)
    assert sorted(passed)==sorted(names+['selected_refusals']),result
    report['slot_replay']=dict(names=passed,output=result,callers=callers)
