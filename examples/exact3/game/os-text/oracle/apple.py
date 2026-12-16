"""Rebind just the framework symbols to a deterministic C-ABI test host."""
import os
import re
import shutil
import json
from runtime import instrument, hits, controls

def scripted(path, dest):
    src=path.read_text()
    src,n=re.subn(r'^#\[link\(name = "\w+", kind = "framework"\)\]\n','',src,flags=re.M)
    assert n==3
    # Leave all type and function bodies intact, including OwnedCf::drop.
    src=re.sub(r'^    (static|fn) ((?:k?CF|k?CT|CG)\w+)',
               r'    #[link_name="script_\2"]\n    \1 \2',src,flags=re.M)
    dest.write_text(src)

def probe(run,here,work,game,args,info):
    src=here/'oracle'
    em=work/'emulator'
    shutil.copytree(src/'adapter',em,dirs_exist_ok=True)
    lib=em/'lib.rs'
    lib.write_text(lib.read_text().replace('target_vendor = "apple"','all()'))
    scripted(game/'os-text/src/apple_ffi.rs',work/'stock_apple.rs')
    scripted(src/'adapter/apple_ffi.rs',em/'apple_ffi.rs')
    for f in ('apple_probe.rs','apple_host.rs','answers.rs','apple_answer.rs'):
        shutil.copyfile(src/f,work/f)
    import apple_cases
    cases=apple_cases.prepare(game,work)
    required=re.findall(r'^pub fn (got_apple_\w+)\(',(here/'apple.lsrk').read_text(),re.M)
    assert required
    old=os.environ['PORT_ABI']
    instrument(work,required+apple_cases.ENGINE,challenge=True)
    binary=work/'apple-test'
    run(*args,work/'apple_probe.rs','-O','-C','overflow-checks=yes','-C','link-arg='+str(work/'port.o'),'-o',binary,cwd=game)
    os.environ['PORT_ABI']=old
    (work/"apple.txt").write_text(run(binary,"--vectors").stdout)
    apple_cases.verify(run,binary,cases,required,info)
    from answers import challenge
    info["apple_refused_stock_answers"]=challenge(run,required,[binary,"--answer"],work)
    result=run(binary).stdout
    assert set(required)==hits(result),result[-600:]
    counts=json.loads(result.splitlines()[-1])
    assert min(counts.values())>=1000000
    info['generated'].update(counts)
    info['apple_refused_skips']=controls(run,required,{n:('scripted Apple calls',binary,work) for n in required})
    print("Scripted CoreText and CoreGraphics",counts,"refused skips",len(required),flush=True)
