"""Re-link the same integration tests against the K in each kmutate copy.

Run prepare once in the build directory populated by check.sh, then
pass the file stem as the argument from kmutate's --run command.
"""
import ctypes
import json
import os
from pathlib import Path
import re
import shutil
import struct
import subprocess
import sys
import tempfile

base = Path(os.environ["CARGO_TARGET_DIR"]).resolve() / "origin-state-work"
os.environ.update(S=str(base), R=str(base/'rust'), PYTHONDONTWRITEBYTECODE="1")
import folds
import join
import locales
import traces

lib = base/'mutations'
darwin = sys.platform=='darwin'
extension = 'dylib' if darwin else 'so'
host_id = r'laser_host__ko7_OsState_[a-f0-9]+_'

def library(name):
    return 'lib'+name+'.'+extension

def call(args, **kw):
    return subprocess.run(list(map(str,args)),check=True,**kw)

def shared(name, folder, dest, faults=False):
    # The generated owner stem includes a digest. Match the baseline
    # binding's link names without changing a single instruction.
    code=(folder/(name+'.c')).read_text()
    if name=='state':
        symbols=re.findall(host_id,code)
        assert len(set(symbols))==1
        code=re.sub(host_id,(lib/'stem').read_text(),code)
    if faults:
        # Inject a failed push at a single ordinal in a disposable native
        # test library. K still decides what to do on that failure.
        code,n=re.subn(r'(?m)^static .*?bool laser_arena_push_(?:sized|u8|u32)\(.*\) \{$',
                       lambda m:m[0]+'\n    if (++os_attempt==os_fail) return false;',code)
        assert n==3,n
        code="""static unsigned os_attempt, os_fail;
unsigned os_inject(unsigned fail) {
    unsigned previous=os_attempt;
    os_attempt=0;
    os_fail=fail;
    return previous;
}
"""+code
    if dest==lib:
        # Instrument only the disposable baseline copy used to check
        # reachability. Ordinary parity builds are uninstrumented.
        def observe(match):
            return match[0]+'\nOS_HIT("'+match[1]+'");'
        code=re.sub(r'(?m)^(?:static )?uint32_t (?:laser_|ostime)(os_\w+)\(.*\) \{',observe,code)
        code=r"""#include <stdatomic.h>
#include <stdio.h>
#include <stdlib.h>
#define OS_HIT(name) do { static atomic_int seen; if(getenv("OS_COVERAGE") && !atomic_exchange(&seen,1)) { FILE* f=fopen(getenv("OS_COVERAGE"),"a"); if(f) {fputs(name "\n",f); fclose(f);} } } while(0)
"""+code
    flags=['-dynamiclib' ,'-install_name','@rpath/'+library(name)] if darwin else ['-shared']
    call(['clang','-std=c11','-ffp-contract=off','-fPIC',*flags,'-O1' if dest==lib else '-O0','-I',folder,
          '-x','c','-','-lm','-o',dest/library(name)],input=code,text=True)

def prepare():
    lib.mkdir(exist_ok=True)
    (lib/'stem').write_text(re.search(host_id,(base/'state/state.c').read_text())[0])
    for name in ['time','state']:
        shared(name,base/name,lib)
    paths=[base/'int/build.rs',base/'tree/engine/origin-state/build.rs']
    orig=Path('oracle/adapter/build.rs').read_text()
    try:
        for path in paths:
            path.write_text(orig.replace('static=', 'dylib=').replace('native={dir}','native='+str(lib)))
        args=['cargo','test','--offline','--locked','--no-run','--tests','--message-format=json']
        out=call(args,cwd=base/'int',stdout=subprocess.PIPE,text=True)
        exes={}
        for line in out.stdout.splitlines():
            item=json.loads(line)
            if item.get('executable'):
                name=item['target']['name']
                exe=lib/name
                if exe.exists(): exe.unlink()
                try:
                    os.link(item['executable'],exe)
                except OSError:
                    shutil.copy(item['executable'],exe)
                exes[name]=exe.name
        manifest=(base/'int/Cargo.toml').read_text()
        expected=set(re.findall(r'(?m)^name="([^"]+)"',manifest)) - {'origin-integration'}
        assert set(exes)==expected,exes
        (lib/'executables.json').write_text(json.dumps(sorted(exes)))
    finally:
        for p in paths: p.write_text(orig)

def batches():
    buf=Path('oracle/folds.bin').read_bytes()
    i=0
    data=[]
    while i<len(buf):
        n=struct.unpack_from('<I',buf,i)[0]
        i+=4
        data.append(buf[i:i+n])
        i+=n
    assert data and i==len(buf)
    return data

def native(name, out, faults=False):
    if name=='state':
        source=join.state()
        limits=traces.boundaries(False).split('fn os_bad_answer(')[1]
        cases=traces.traces()+folds.tests(batches())+'\nfn os_bad_answer('+limits
        pragma='owner OsState:'
        source=source.replace(pragma,cases+'\n'+pragma)
        flags=['--owner','OsState']
        prefix='laser_'
    else:
        cases=locales.time_tests()
        source=join.time_src()+cases
        flags=['--symbol-prefix','ostime']
        prefix='ostime'
    module=out/(name+'.lsrk')
    module.write_text(source)
    abi=out/name
    abi.mkdir()
    call([os.environ['LASER'],'build',module,'--dev','--lean',*flags,
          '--emit-abi',abi,'--static-lib',abi/('lib'+name+'.a')])
    shared(name,abi,out,faults)
    dll=ctypes.CDLL(str(out/library(name)))
    tests=re.findall(r'pub fn (test_os_\w+)\(\) -> (\w+):',cases)
    assert tests
    for test,kind in tests:
        flag=kind=='bool'
        result=ctypes.c_bool() if flag else ctypes.c_uint32(0xffffffff)
        status=getattr(dll,prefix+test)(ctypes.byref(result))
        assert not status and result.value==int(flag),(test,status,result.value)
    if faults:
        for contract in ['bridge','reclaim','forward','depth']:
            test='test_os_contract_'+contract
            invoke=getattr(dll,prefix+test)
            dll.os_inject(0)
            result=ctypes.c_uint32(0xffffffff)
            assert not invoke(ctypes.byref(result)) and result.value==0
            attempts=dll.os_inject(0)
            assert attempts>0
            for i in range(1,attempts+1):
                dll.os_inject(i)
                status=invoke(ctypes.byref(result))
                assert status,(test,status,'allocation',i)
            dll.os_inject(0)
            print('allocation failures',contract,attempts,flush=True)
    print(len(tests),'native K replays passed',flush=True)

def integration(out,full=True):
    env=os.environ.copy()
    key='DYLD_LIBRARY_PATH' if darwin else 'LD_LIBRARY_PATH'
    env[key]=os.pathsep.join([str(out),str(lib),*([env[key]] if env.get(key) else [])])
    for name in ['state','time']:
        run=call([lib/('adapter_'+name)],env=env,cwd=base/'int',stdout=subprocess.PIPE)
        assert run.stdout==Path('oracle/'+name+'.txt').read_bytes(),name
    call([lib/"adapter_notebook"],env=env,cwd=base/"int")
    for name in json.loads((lib/'executables.json').read_text()):
        if name.startswith('adapter_'): continue
        if not full and name not in ('origin_adapter','compiled'): continue
        call([lib/name,'--quiet','--test-threads=1'],cwd=base/'int',env=env,timeout=45)

def portable(out):
    os.environ['PATH']=str(base/'bin')+os.pathsep+os.environ['PATH']
    module=out/'portable_tests.lsrk'
    module.write_text(traces.portable_tests(batches()))
    wasm=module.with_suffix('.wasm')
    call([os.environ['LASER'],'build',module,'--release','--lean','--target=wasm32',
          '--wasm-ld-arg','-z','--wasm-ld-arg','stack-size=1048576','-o',wasm])
    call(['node','oracle/wasm.js',wasm])

if __name__=='__main__':
    mode=sys.argv[1]
    if mode=='prepare':
        prepare()
        path=lib/'coverage.log'
        path.write_text('')
        os.environ['OS_COVERAGE']=str(path)
        seen=lib/'entries.log'
        seen.write_text('')
        os.environ['OS_ENTRIES']=str(seen)
        os.environ['OS_FORCE_COLLECTION']='1'
        integration(lib)
        expected=set((base/'entries').read_text().splitlines())
        entries=set(seen.read_text().splitlines())
        print('entries',len(entries),'missing',sorted(expected-entries))
        assert entries==expected
        called=set(path.read_text().splitlines())
        functions=set(re.findall(r'fn (os_\w+)\(',join.state()+join.time_src()))
        print('runtime', len(called), 'missing', sorted(functions-called))
        assert functions<=called
        with tempfile.TemporaryDirectory(dir=lib) as tmp:
            native('state',Path(tmp),faults=True)
    else:
        with tempfile.TemporaryDirectory(dir=lib) as tmp:
            out=Path(tmp)
            if mode=='wasm':
                portable(out)
            else:
                native('time' if mode in ('time','debug','debug_data') else 'state',out,faults=mode in ('plan','collector','heap'))
                integration(out,full="--full" in sys.argv)
