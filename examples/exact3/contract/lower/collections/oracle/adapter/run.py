"""Install projections in a scratch copy. The test tree stays byte-identical."""
from pathlib import Path
import json, os, re, shutil, subprocess, sys
adapter=Path(__file__).resolve().parent
tree=Path(os.environ['RUST_TREE']).resolve()
work=Path.cwd()
overlay=work/'exact3'
if not overlay.exists():
    shutil.copytree(tree,overlay,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
else:
    shutil.copyfile(tree/'contract/lower/src/collection.rs',overlay/'contract/lower/src/collection.rs')
lower=overlay/'contract/lower/src'
for name in ["lib.rs","asserts.rs"]:
    shutil.copyfile(tree/"contract/lower/src"/name,lower/name)
sys.path.insert(0,str(adapter.parent))
from frontend import install as install_types
types=overlay/'contract/types/src'
for name in ['collections.rs','lib.rs','actions.rs']:
    shutil.copyfile(tree/'contract/types/src'/name,types/name)
install_types(types)
import providers
providers.install(work,overlay)

def replace(path,start,end,name):
    f=lower/path
    s=f.read_text()
    i=s.index(start)
    j=s.index(end,i) if end else len(s)
    f.write_text(s[:i]+(adapter/name).read_text()+'\n'+s[j:])

replace('collection.rs','/// Refuse publication','fn is_virtual_list','port.rs')
from install import install
install(lower)
(lower/'origin.rs').write_text((adapter/'origin.rs').read_text()+'\n'+(adapter/'loan.rs').read_text())
shutil.copyfile(adapter/'actions.rs',lower/'origin/actions.rs')
(lower/'origin/abi_edges.rs').write_text((adapter/'edges.rs').read_text()+
    '\nuse crate as lower;\n#[test]\n'+(adapter/'live.rs').read_text()+providers.replay(work))
# Keep the original module intact. Replay the same tests a second time
# through the alternate helper bindings, with byte-identical assertions.
original=(lower/'origin/work.rs').read_text()
cases=re.findall(r'(?ms)^#\[test\]\nfn .*?^\}',original)
assert cases and len(cases)==original.count('#[test]')
(lower/'origin/work_abi.rs').write_text((adapter/'work.rs').read_text()+'\n'+'\n'.join(cases)+'\n')
env=dict(os.environ,CARGO_TARGET_DIR=str(work/'hosted'),CARGO_PROFILE_TEST_DEBUG='0',RUSTC_WRAPPER=str(adapter/'wrapper.py'),
         CL_FFI=str(work/'libcl_ffi.rlib'), FMT_FFI=str(work/'providers/libformat_ffi.rlib'),RUST_TEST_THREADS='2',
         RUSTDOCFLAGS=f'-L dependency={work}/providers --extern format_ffi={work}/providers/libformat_ffi.rlib -L dependency={work} --extern cl_ffi={work}/libcl_ffi.rlib')
def suite(package,*args):
    cmd=['cargo','test','--offline','--locked','-p',package,*args]
    print(' '.join(cmd),flush=True)
    log=work/(package+'.log')
    trace=work/(package+'.trace')
    trace.unlink(missing_ok=True)
    env['CL_COLLECTION_TRACE']=str(trace)
    abi=work/(package+'.abi')
    abi.unlink(missing_ok=True)
    env['CL_ABI_TRACE']=str(abi)
    with log.open('w') as f:
        p=subprocess.run(cmd,cwd=overlay,stdout=f,stderr=subprocess.STDOUT,env=env)
    text=log.read_text()
    if p.returncode:
        print(text[-3600:],flush=True)
        return None
    results=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',text)
    passed,failed,ignored=[sum(map(int,col)) for col in zip(*results)]
    extra=re.findall(r'^test origin::(?:work_abi|abi_edges)::.+ \.\.\. ok$',text,re.M)
    if package=='contract-lower' and not args:
        original=set(re.findall(r'^test origin::work::(.+) \.\.\. ok$',text,re.M))
        replay=set(re.findall(r'^test origin::work_abi::(.+) \.\.\. ok$',text,re.M))
        assert original and original==replay, (original,replay)
    observed=trace.read_text().splitlines() if trace.exists() else []
    print(package,passed,'passed,',ignored,'ignored,',len(observed),'K calls traced',flush=True)
    return dict(command=' '.join(cmd),passed=passed-len(extra),additional=len(extra),failed=failed,ignored=ignored,calls=len(observed),observed=sorted(set(observed)))
if sys.argv[1:]:
    sys.exit(0 if suite('contract-lower',*sys.argv[1:]) else 1)
checks={name:suite(name) for name in ['contract-lower','exact-engine-origin']}
(work/'integration.json').write_text(json.dumps(checks))
if not all(checks.values()): sys.exit(1)
