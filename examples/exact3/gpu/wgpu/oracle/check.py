from link import link
import json, os, platform, re, shutil, subprocess, sys
from pathlib import Path

env = os.environ
scratch = Path(env['TMPDIR'])
laser = env['LASER']
source = scratch/'wgpu.lsrk'
gpu = scratch/'gpu'
root = Path.cwd()
log = []
def run(*cmd, cwd=root, expect=0):
    result = subprocess.run(cmd, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    msg = result.stdout
    command = ' '.join(map(str,cmd)).replace(str(scratch),'$S').replace(laser,'$LASER')
    log.append(dict(command=command, status=result.returncode))
    (scratch/f'run{len(log)}.log').write_text(msg)
    if (result.returncode==0) != (expect==0):
        print(command, msg[-3000:])
        raise SystemExit(1)
    print(command, msg[-250:],flush=True)
    return msg

def assemble():
    return '\n'.join(Path(f).read_text() for f in Path('order').read_text().split())

def replay(impl, lines):
    tests=[block for block in Path('oracle/private.lsrk').read_text().split('\n\n') if all(('fn '+n+'(') in impl or ('fn '+n+'(') in block for n in re.findall(r'(?<!test_)\b(wg_\w+)\(',block))]
    for i in range(0,len(lines),24):
        tests.append(f'pub fn test_wg_{i}() -> bool:')
        tests.extend(f'\tif not ({line}): return false' for line in lines[i:i+24])
        tests.append('\treturn true')
    f = scratch/'replay.lsrk'
    f.write_text(impl+'\n'+'\n'.join(tests)+'\n')
    return f

impl=assemble()
vectors=Path('oracle/vectors.txt')
mode=sys.argv[1] if len(sys.argv)>1 else 'check'
if mode=='replay':
    lines=vectors.read_text().splitlines()+Path('oracle/batches.txt').read_text().splitlines()
    if 'WG_FILE' in env:
        impl=Path(env['WG_FILE']).read_text()
        if env["WG_FILE"]=="execute.lsrk": impl="\n".join(Path(p).read_text() for p in ["types.lsrk","vendor/device/types.lsrk","vendor/base/005/text.lsrk"])+impl
        names=set(re.findall(r'pub fn (wg_\w+)',impl))
        if env['WG_FILE']=='submit.lsrk':
            impl=assemble()
            names=set(re.findall(r'pub fn (wg_\w+)',Path('submit.lsrk').read_text()))
        if env['WG_FILE']=='lib.lsrk': names.add('wg_cancel_trace')
        lines=[v for v in lines if v.split('(')[0] in names]
    import tempfile
    with tempfile.TemporaryDirectory(dir=scratch) as tmp:
        scratch=Path(tmp)
        run(laser,'test',replay(impl,lines))
    sys.exit()
source.write_text(impl)
build=run(laser,'build',source,'--release','--lean','--emit-abi',scratch/'abi','--static-lib',scratch/'libwg.a')
wasm=run(laser,'build',source,'--release','--lean','--target=wasm32','-o',scratch/'wgpu.wasm')
if mode=='build': sys.exit()
tree=Path(env['RUST_TREE'])
if gpu.exists(): shutil.rmtree(gpu)
shutil.copytree(tree/'gpu',gpu,ignore=shutil.ignore_patterns('target','.git'))
src=gpu/'wgpu/src'
if mode=='bench':
    link(src,scratch)
    shutil.copy('oracle/bench.rs',src)
    with (src/'lib.rs').open('a') as f: f.write('#[cfg(test)] mod bench;\n')
    result=run('cargo','test','--locked','--offline','--release','-p','exact-gpu-wgpu','--lib','bench::usage_baseline','--','--nocapture',cwd=gpu)
    pairs=re.findall(r'PAIR (.+)',result)
    assert len(pairs)==11
    csv='round,rust_ns,k_ns,checksum\n'+'\n'.join(pairs)+'\n'
    print(csv)
    Path('oracle/bench.csv').write_text(csv)
    sys.exit()
with (src/"window.rs").open("a") as f: f.write(Path("oracle/window.rs").read_text())
with (src/"execute.rs").open("a") as f: f.write(Path("oracle/execute.rs").read_text())
with (src/"upload.rs").open("a") as f: f.write(Path("oracle/upload.rs").read_text())
for name in ['harvest','dictionary','conversions']: shutil.copy(f'oracle/{name}.rs',src)
with (src/'lib.rs').open('a') as f: f.write('\n#[cfg(test)] mod harvest; #[cfg(test)] mod conversions;\n')
cargo=['cargo','test','--offline','--locked','-p','exact-gpu-wgpu']
raw=run(*cargo,'--lib','harvest::vectors','--','--nocapture',cwd=gpu)
lines=re.findall(r'VECTOR (.+)',raw)
assert lines and '1 passed' in raw
if mode=='record': vectors.write_text('\n'.join(lines)+'\n')
assert lines==vectors.read_text().splitlines()
lines+=Path('oracle/batches.txt').read_text().splitlines()
out=run(laser,'test',replay(impl,lines))
mutant=impl.replace('if got<2:', 'if got<1:')
assert mutant!=impl
failure=run(laser,'test',replay(mutant,lines),expect=1)
assert 'test_wg_' in failure
data=dict(exact3=env['EXACT3_PIN'],laser=env['K_PIN'],host=platform.platform(),rustc=subprocess.check_output(['rustc','--version'],text=True).strip(),
          commands=log,native=build[:500],wasm=wasm[:500],vectors=len(lines),arms=out[-250:],mutations=1)
Path('evidence.json').write_text(json.dumps(data,indent=2)+'\n')
if mode in ('integration','check'):
    from adapter.install import install
    shutil.copytree(tree/'gpu/wgpu/src',src,dirs_exist_ok=True)
    link(src,scratch)
    install(src)
    run(*cargo,'-p','exact-gpu-bake','--all-targets','--no-fail-fast',cwd=gpu)
