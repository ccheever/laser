import json, os, pathlib, platform, shutil, subprocess, sys
P = pathlib.Path
work = P(sys.argv[1])
rust = P(os.environ["RUST_TREE"]).resolve()
crate = rust / 'semantics/vm-extract'
laser = os.environ['LASER']
evidence = dict(rust_pin=os.environ['EXACT3_PIN'], compiler_pin=os.environ['K_PIN'],
                host=platform.platform(), commands=[])

def run(*cmd):
    evidence['commands'].append(' '.join(map(str,cmd)).replace(str(work),'$WORK').replace(laser,'$LASER'))
    return subprocess.check_output(cmd, text=True)

evidence['rustc'] = run('rustc','--version').strip()
ref = work/'reference'
ref.mkdir()
(ref/'src').symlink_to(crate/'src')
(ref/'Cargo.toml').write_text((crate/'Cargo.toml').read_text().replace('../../plan',str(rust/'plan')))
# Preserve every pinned package and fill the one missing manifest edge.
lock=(crate/'Cargo.lock').read_text()
simd=next(p for p in (rust/'Cargo.lock').read_text().split('[[package]]') if p.startswith('\nname = "simdutf8"'))
(ref/'Cargo.lock').write_text(lock.replace(' "sha2",',' "sha2",\n "simdutf8",')+'\n[[package]]'+simd)
examples=ref/'examples'
examples.mkdir()
for name in ['leaves','value']:
    shutil.copy('oracle/'+name+'.rs',examples)
cargo=['--release','--offline','--locked','--manifest-path',ref/'Cargo.toml']
leaves=run('cargo','run',*cargo,'--example','leaves')
if sys.argv[2]=='record':
    P('oracle/leaves.txt').write_text(leaves)
if leaves!=P('oracle/leaves.txt').read_text(): sys.exit('reference drift')
src='\n'.join(P(path).read_text() for path in ['vendor/plan/records.lsrk','opcode.lsrk','machine.lsrk'])
native=work/'native.lsrk'
native.write_text(src+'\n'+P('owner.lsrk').read_text())
evidence['owner']=json.loads(run(laser,'build',native,'--owner','VmMachine','--release','--lean','--emit-abi',work/'native','--static-lib',work/'libvm.a','--json'))
tests='\npub fn test_vm_leaves() -> bool:\n'
for line in leaves.splitlines():
    a,b,x,y,want = line.split()
    tests+=f'\tif vm_equal_leaf(a: {a}, b: {b}, x: {x}, y: {y})!={want}: return false\n'
tests+='\treturn true\n'
unit=work/'cases.lsrk'
unit.write_text(src+tests)
def replay():
    result=json.loads(run(laser,'test',unit,'--json'))
    assert result['ok'] and result['passed']>0 and all(e['status']=='complete' for e in result['entries'])
    return result['passed']
evidence['tests']=replay()
evidence['vectors']=len(leaves.splitlines())
evidence['build']=json.loads(run(laser,'build',unit,'--release','--lean','--emit-abi',work/'abi','--json'))
evidence["build"].pop("obj_path",None)
unit.write_text(src.replace('x==y','x!=y')+tests)
try:
    replay()
except subprocess.CalledProcessError as err:
    assert json.loads(err.output)['failed']>0
else:
    sys.exit('accepted flipped boolean equality')
evidence['mutations_refused']=1
P('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
