"""On Darwin, add runtime allocation requests to the Rust meter after bench."""
from run import run, work, source_code, abi, rust, P, os
from adapter.install import patch, package

assert (work/'publish.lsrk').read_text()==source_code()
original=(rust/package/'src/publisher.rs').read_text()
assert (work/'reference.rs').read_text()==original
assert (work/'subject.rs').read_text()==patch('publisher',original)
out=work/'libmeasured.a'
run('llvm-objcopy','--redefine-sym','_malloc=_ce_count_malloc',
    '--redefine-sym','_realloc=_ce_count_realloc',abi/'libpublish.a',out)
symbols=run('nm','-u',out).split()
assert all('_ce_count_'+f in symbols and '_'+f not in symbols for f in ['malloc','realloc'])
driver=P('oracle/measured.rs').read_text().split('    for i in 0..16{')[0]+'    spill_control();\n}\n'
(work/'meter.rs').write_text(driver+P('oracle/memory.rs').read_text())
release=P(os.environ['CARGO_TARGET_DIR'])/'release'
flags=['rustc','--edition=2021','-O','-Cpanic=abort','-Awarnings']
run(*flags,'--crate-type=rlib','--crate-name=publish_k',abi/'publish.rs',
    '-L',work,'-lstatic=measured','-o',work/'libmeter.rlib')
import json
build=run('cargo','build','--offline','--locked','--release','-p','exact-scene','--message-format=json',cwd=rust)
paths={P(f).parent for line in build.splitlines() if line.startswith('{')
       for f in json.loads(line).get('filenames',[]) if f.endswith(('.rlib','.so','.dylib'))}
deps=['-Ldependency='+str(p) for p in sorted(paths)]
run(*flags,work/'meter.rs',*deps,
    '--extern','exact_scene='+str(release/'libexact_scene.rlib'),
    '--extern','publish_k='+str(work/'libmeter.rlib'),'-o',work/'meter')
lines=run(work/'meter').splitlines()
before=(work/'publication.txt').read_text().splitlines()[1:3]
control=lines.pop()
assert control.startswith("4096-word spill control ")
assert len(lines)==2 and lines[0]==before[0]
def parse(line):
    return [int(n) for n in line.split()[1:]]
stock,bridge=map(parse,lines)
prior=parse(before[1])
assert stock[0]==prior[0]==bridge[0] and bridge[1]>=prior[1] and bridge[2]>=prior[2]
runtime=[a-b for a,b in zip(bridge[1:],prior[1:])]
result='Rust then bridge including K runtime: checksum, requests, cumulative bytes.\n'
result+='\n'.join(lines)+'\nK runtime only: %d %d\n'%tuple(runtime)
result+=control+'\n'
print(result)
(work/'memory.txt').write_text(result)
