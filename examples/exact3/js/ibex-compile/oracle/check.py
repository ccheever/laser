import hashlib
import json
import os
import platform
from pathlib import Path
import shlex
import subprocess
import sys

from join import join

root = Path.cwd()
env = os.environ
laser = env['LASER']
work = Path(env['CARGO_TARGET_DIR']).resolve() / 'jic'
work.mkdir(exist_ok=True, parents=True)
env['TMPDIR'] = str(work)
mode = sys.argv[1:] or ['all']
e = dict(host=platform.platform(), commands=[])

def run(*cmd, cwd=work):
    desc = shlex.join(map(str,cmd)).replace(laser,'$LASER').replace(str(work),'$WORK').replace(str(root),'$CRATE')
    desc = desc.replace(env['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR')
    if ' -L dependency=' in desc:
        desc = desc.split(' -L dependency=')[0]+' [Cargo dependency paths] -o '+str(cmd[-1])
    e['commands'].append(desc)
    print(desc,flush=True)
    return subprocess.check_output(cmd,cwd=cwd,text=True)

def rustc(exe, source, *extra, release=False):
    args = ['cargo','build','--offline','--locked','-p','exact-js-ibex-compile','--message-format=json']
    if release:
        args.append('--release')
    libs = {}
    paths = set()
    if 'JIC_ARTIFACTS' in env:
        artifacts=Path(env['JIC_ARTIFACTS']).read_text()
        e['commands'].append(' '.join(args)+' (saved Cargo output)')
    else:
        artifacts=run(*args,cwd=rust)
    for line in artifacts.splitlines():
        row = json.loads(line)
        if row['reason']=='compiler-artifact':
            for file in row['filenames']:
                if file.endswith(('.rlib','.so','.dylib')):
                    paths.add(Path(file).parent)
                    libs[row['target']['name']] = Path(file)
    link = []
    for name in ['exact_js_ibex_compile','exact_js_api']:
        link.extend(['--extern',name+'='+str(libs[name])])
    for parent in sorted(paths):
        link.extend(['-L','dependency='+str(parent)])
    run('rustc','--edition=2021',root/'oracle'/source,*link,*extra,'-o',exe)

def lit(h):
    return 'b"' + ''.join('\\x%02x'%b for b in bytes.fromhex(h)) + '"'

def replay(src, vectors):
    code = src + '\n' + Path('oracle/replay.lsrk').read_text()
    for i, line in enumerate(vectors.splitlines()):
        op,s,tag,expected = line.split('\t')
        code += f'\nfn test_{op}_{i}() -> bool:\n  return jic_case(s:{lit(s)},tag:{tag},expected:{lit(expected)})\n'
    (work/'replay.lsrk').write_text(code)
    try:
        r = json.loads(run(laser,'test','replay.lsrk','--json'))
    except subprocess.CalledProcessError as err:
        print(err.output[:4000])
        raise
    entry, = r['entries']
    assert r['ok'] and not r['entry_errors'] and not r['failed'] and entry['status']=='complete'
    assert entry['path']=='replay.lsrk' and r['passed']==len(entry['tests'])==code.count('fn test_')
    return r['passed']

src = join()
(work/'jic.lsrk').write_text(src)
if mode==['replay']:
    print(replay(src,Path('oracle/vectors.tsv').read_text()))
    sys.exit()
e['compiler'] = run(laser,'--version').strip()
e['compiler_pin'] = e['compiler'].split('git=')[1].split()[0]
assert e['compiler_pin']==env['K_PIN']
base = max(Path('../../base/snapshot').glob('[0-9]*'))
assert Path('vendor/base/text.lsrk').read_bytes()==(base/'text.lsrk').read_bytes()
print('base',base.name)
e['base_snapshot']=base.name
build = json.loads(run(laser,'build','jic.lsrk','--release','--lean','--emit-abi','abi','--static-lib','libjic.a','--json'))
assert build['ok'] and build['verification_mode']=='lean4'
e['rung1'] = dict(approved=build['lean_approved'],residual=build['portable_k']['residual_sites'])
if mode==['build']:
    sys.exit()
rust = Path(env['RUST_TREE']).resolve()
source = rust/'js/ibex-compile/src/lib.rs'
env['JIC_SOURCE']=str(source)
e.update(rust_pin=env['EXACT3_PIN'],rustc=run('rustc','--version').strip(),source_sha256=hashlib.sha256(source.read_bytes()).hexdigest())
assert e['rustc'].startswith('rustc 1.100.1 ')
rustc('reference','reference.rs')
vectors = run('./reference')
(work/'vectors.tsv').write_text(vectors)
assert vectors == Path('oracle/vectors.tsv').read_text()
e['three_arm_tests'] = replay(src,vectors)
(work/'evidence.json').write_text(json.dumps(e,indent=2)+'\n')
print(e['three_arm_tests'],work/'evidence.json')
