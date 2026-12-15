"""Measure runtime reach on a separate copy of the generated C test unit."""
import json, os, re, subprocess
from pathlib import Path

pkg = {'data':'caltrain-data','vim':'exact-vim','llp':'llp-terminal','harness':'harness-terminal'}[Path.cwd().name]
work = Path(os.environ['CARGO_TARGET_DIR']).resolve() / ('app-' + pkg)
names = sorted(name for p in Path('.').glob('*.lsrk')
               for name in re.findall(r'^(?:pub )?fn (\w+)\(', p.read_text(), re.M))
src = (work/'tests.lsrk').read_text()
if Path('oracle/edges.lsrk').exists():
    src += '\n' + Path('oracle/edges.lsrk').read_text()
(work/'trace.lsrk').write_text(src)
cmd = [os.environ['LASER'],'build','trace.lsrk','--dev','--lean','--emit-abi','trace']
subprocess.run(cmd, cwd=work, stdout=subprocess.DEVNULL, check=True)
c = (work/'trace/trace.c').read_text()
tests = re.findall(r'^uint32_t laser_(test_\w+)\(bool \*out_ret\) \{', c, re.M)
if not tests:
    raise SystemExit('missing test exports')
# Log execution only. Never link this object into the library or parity tests.
for i, name in enumerate(names):
    pattern = r'^(?:static )?uint32_t laser_' + name + r'\(.*?\) \{'
    c,n = re.subn(pattern, lambda m: m[0] + f' seen[{i}] = 1;', c, flags=re.M)
    if n != 1:
        raise SystemExit(f'missing generated body for {name}')
probe = [f'static int seen[{len(names)}];', c, '#include <stdio.h>', 'int main(void) { bool ok;']
probe += [f'if (laser_{t}(&ok) || !ok) {{ puts("{t} failed"); return 1; }}' for t in tests]
probe += [f'if (seen[{i}]) puts("{name}");' for i,name in enumerate(names)]
probe.append('return 0; }')
(work/'hits.c').write_text('\n'.join(probe))
compile_cmd = ['clang','-std=c11','-ffp-contract=off','-O0','-Itrace','hits.c','-lm','-o','hits']
subprocess.run(compile_cmd,cwd=work,check=True)
seen = subprocess.check_output(['./hits'], cwd=work, text=True).splitlines()
missing = sorted(set(names)-set(seen))
print(pkg, 'executed', len(seen), 'of', len(names), 'application functions. Unreached', missing)
record = work/'evidence.json'
if record.exists():
    e = json.loads(record.read_text())
    e['runtime_reach'] = dict(commands=[' '.join(['laser']+cmd[1:]),' '.join(compile_cmd),'./hits'],
                              tests=len(tests),executed=seen,unreached=missing)
    if len(tests) != e['parity_tests'] + e.get('private_boundaries',{}).get('native_and_wasm',0):
        raise SystemExit('test count changed in reachability probe')
    record.write_text(json.dumps(e,indent=2)+'\n')
if missing:
    raise SystemExit('a claimed K function did not run')
