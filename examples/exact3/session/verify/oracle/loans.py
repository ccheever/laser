"""Profile output loans and test a smaller allocation policy in scratch.

Run after check.sh, passing the path of the resulting work directory.
The comparison never changes the integration overlay or committed adapter.
"""
import collections
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import statistics
import subprocess
import sys
import tempfile

work = Path(sys.argv[1]).resolve()
build=json.loads((work/'build.json').read_text())
assert build['compiler']==os.environ['K_PIN'] and build['rust_pin']==os.environ['EXACT3_PIN']
assert build['native_sha256']==hashlib.sha256((work/'libvfy.a').read_bytes()).hexdigest()
tree = Path(os.environ['RUST_TREE']).resolve()
env = dict(os.environ, CARGO_NET_OFFLINE='true', RUST_TREE=str(tree))
if env.get('VFY_ORACLE_TARGET_DIR'):
    env['CARGO_TARGET_DIR'] = env['VFY_ORACLE_TARGET_DIR']
experiment = Path(tempfile.mkdtemp(dir=work, prefix='loans-'))
cargo = ['cargo','build','--offline','--locked','-p','exact-session-verify',
         '--config','profile.dev.package.exact-session-verify.opt-level=3',
         '--message-format=json-render-diagnostics']
libs = {}
paths = {work}
for line in subprocess.check_output(cargo,cwd=tree,env=env,text=True).splitlines():
    event = json.loads(line)
    if event['reason'] != 'compiler-artifact':
        continue
    for p in map(Path,event['filenames']):
        if p.suffix in ('.rlib','.so','.dylib','.dll'):
            paths.add(p.parent)
        if p.suffix=='.rlib':
            libs[event['target']['name']] = p

manifest = (tree/'session/verify/Cargo.toml').read_text()
deps = manifest.split('[dependencies]')[1].split('[dev-dependencies]')[0]
args = ['rustc','-O','--edition=2021','-Lnative='+str(work),'-lstatic=vfy']
args.extend('-Ldependency='+str(p) for p in sorted(paths))
for name in ['exact_session_verify']+[s.replace('-','_') for s in re.findall(r'^([a-z0-9_-]+) = ',deps,re.M)]:
    args.extend(['--extern',name+'='+str(libs[name])])

def variant(tag, caps=None):
    dst = experiment/tag
    shutil.copytree(work/'overlay',dst)
    for name in ('walk','urls','facts','lib'):
        p = dst/(name+'.rs')
        original = p.read_text()
        assert original == Path('oracle/adapter',p.name).read_text()
        first = original.index('    let mut dst = vec![0;')
        call = original.index('    let size = vfy::',first)
        check = original.index('    assert!(size > 0 && size <= dst.len() as u64);',call)
        if caps is None:
            changed = original[:check] + '    eprintln!("loan '+name+' {} {}", dst.len(),size);\n'
        else:
            # Every selected writer reports the required size even on a
            # short loan. Discard the first attempt before a single retry.
            changed = original[:first] + f'    let mut dst = vec![0; {caps[name]}];\n'
            changed += original[call:check] + '    let size = if size > dst.len() as u64 {\n'
            changed += '        dst = vec![0; size as usize];\n' + original[call:check]
            changed += '        size\n    } else { size };\n'
        p.write_text(changed+original[check:])
    rlib=dst/'libvfy_overlay.rlib'
    subprocess.run([*args,'--crate-name=vfy_overlay','--crate-type=rlib',dst/'lib.rs',
                    '--extern','vfy='+str(work/'libvfy.rlib'),'-o',rlib],check=True,env=env)
    exe=dst/'integrated'
    subprocess.run([*args,'oracle/integrated.rs','--extern','vfy_overlay='+str(rlib),
                    '-o',exe],check=True,env=env)
    return exe

profile = variant('instrumented')
trace = subprocess.run([profile,'verify'],check=True,capture_output=True,text=True,env=env)
samples = collections.defaultdict(list)
for line in trace.stderr.splitlines():
    if line.startswith('loan '):
        _,name,cap,size=line.split()
        samples[name].append((int(cap),int(size)))
assert set(samples)=={'walk','urls','facts','lib'}
caps = {}
summary = {}
for name,rows in samples.items():
    sizes = sorted(n for _,n in rows)
    # Select the first power of two that covers at least 90% of writes.
    p90=sizes[(len(sizes)*9-1)//10]
    cap=1<<(p90-1).bit_length()
    caps[name]=cap
    summary[name]=dict(calls=len(rows),allocated=sum(c for c,_ in rows),written=sum(sizes),
        p90=p90,trial_initial=cap,retries=sum(n>cap for n in sizes),
        trial_allocated=cap*len(rows)+sum(n for n in sizes if n>cap))
print(summary,file=sys.stderr,flush=True)
trial = variant('fitted',caps)
pairs=collections.defaultdict(list)
for line in subprocess.check_output([trial,'bench'],text=True,env=env).splitlines():
    name,*row=line.split()
    pairs[name].append(list(map(int,row)))
out=dict(compiler=env['K_PIN'],rust_pin=env['EXACT3_PIN'],host=os.uname().machine,
         rustc=subprocess.check_output(['rustc','--version'],text=True).strip(),
         native_sha256=build['native_sha256'],source_sha256=hashlib.sha256((work/'verifier.lsrk').read_bytes()).hexdigest(),
         profile=summary,columns=['rust_ns','trial_ns','rust_control_ns'])
assert set(pairs)=={'integrated_hello','integrated_routes'}
for name,rows in pairs.items():
    assert len(rows)==21 and all(len(r)==3 and min(r)>0 for r in rows)
    change=sorted(100*(k/r-1) for r,k,_ in rows)
    out[name]=dict(pairs=rows,median_percent=statistics.median(change),
        interval_percent=[change[5],change[15]],
        control_percent=statistics.median(100*(c/r-1) for r,_,c in rows))
out['peak_rss_bytes']={}
for mode in ('rust','k'):
    proc=subprocess.Popen([trial,mode],env=env)
    _,status,usage=os.wait4(proc.pid,0)
    proc.returncode=os.waitstatus_to_exitcode(status)
    assert proc.returncode==0
    out['peak_rss_bytes'][mode]=usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024)
print(json.dumps(out,indent=2))
