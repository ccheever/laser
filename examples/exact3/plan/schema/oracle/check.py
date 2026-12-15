"""Build in scratch. The Rust checkout and shared declarations stay read-only."""
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shlex
import shutil
import subprocess
import sys
import tempfile

env = os.environ
lane = Path(env['LANE_ROOT'])
rust = lane / 'rust'
pins = Path(env['KPORT'])
src = Path.cwd()
work = Path(tempfile.mkdtemp(prefix='schema-', dir=env['TMPDIR']))
laser = env['LASER']
print(work, flush=True)
(work / 'ar').symlink_to(shutil.which('llvm-ar'))
env['PATH'] = str(work) + ':' + env['PATH']
report = dict(exact3_pin=(pins/'exact3-pin').read_text().strip(),
              compiler_pin=(pins/'compiler-pin').read_text().strip(),
              host=platform.platform(), commands=[], files={}, ok=False)

def run(rung, *args, cwd=work, reject=False):
    cmd = shlex.join(list(map(str, args)))
    for path, name in [(work, '$WORK'), (src, '$SRC'), (lane, '$LANE_ROOT'), (laser, '$LASER')]:
        cmd = cmd.replace(str(path), name)
    entry = dict(rung=rung, command=cmd)
    report['commands'].append(entry)
    print(cmd[:160], flush=True)
    p = subprocess.run(args, cwd=cwd, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    entry['exit'] = p.returncode
    if bool(p.returncode) != reject:
        entry['failure'] = p.stdout[-2000:]
        raise RuntimeError(entry['failure'])
    if '--json' in args:
        info = json.loads(p.stdout)
        if 'passed' in info:
            assert set(info['arms']) == {'native-o3','native-asan-ubsan','pilot'}
            assert bool(info['failed']) == reject
            entry.update(arms=info['arms'], passed=info['passed'], failed=info['failed'])
        else:
            assert info['lean_certify_ok'] and info['verification_mode']=='lean4'
            entry.update(approved=info['lean_approved_sites'], residual=len(info['lean_residuals']))
    if 'test result: ok.' in p.stdout:
        entry['passed'] = sum(map(int,re.findall(r'test result: ok\. (\d+) passed',p.stdout)))
    return p.stdout

def harvest(bench=False):
    log = run(2,'cargo','test','--offline','--locked','-p','exact-plan','--test','digest',
              '--message-format=json',*(['--release'] if bench else []),cwd=rust)
    libs = {}
    for line in log.splitlines():
        if line.startswith('{'):
            for file in json.loads(line).get('filenames', []):
                if file.endswith('.rlib'):
                    libs[Path(file).name[3:].split('-')[0]] = Path(file)
    for name, path in [('digest.rs',rust/'plan/build/digest.rs'),
                       ('harvest.rs',src/'oracle/harvest.rs')]:
        (work/name).symlink_to(path)
    flags = ['-Ldependency='+str(p) for p in sorted(set(f.parent for f in libs.values()))]
    for name in ['exact_plan','serde_json','sha2']:
        flags.extend(['--extern',name+'='+str(libs[name])])
    if bench:
        (work/'format.json').symlink_to(rust/'plan/tables/format.json')
        (work/'bench.rs').symlink_to(src/'oracle/bench.rs')
        env['SCHEMA_BINDINGS'] = str(work/'schemaabi/schema.rs')
        run(0,run(0,'rustup','which','rustc',cwd=rust).strip(),'--edition=2021','bench.rs',
            '-Copt-level=3','-Clto=thin','-Ccodegen-units=1',*flags,'-L.','-lstatic=schema')
        print('rust_ns,k_ns,rust_control_ns')
        print(run(0,'./bench'))
        return
    run(2,run(2,'rustup','which','rustc',cwd=rust).strip(),'--edition=2021','harvest.rs',*flags)
    vectors = run(2,'./harvest')
    report['vectors_sha256'] = hashlib.sha256(vectors.encode()).hexdigest()
    return vectors

def join(*parts):
    return '\n'.join(re.sub(r'(?m)^from .*\n','',(src/(p+'.lsrk')).read_text()) for p in parts)

def build(name, code, wasm=False):
    path = name+'.lsrk'
    (work/path).write_text(code)
    for target in ['native64'] + (['wasm32'] if wasm else []):
        option = '--target='+target
        run(1,laser,'verify',path,option,'--lean','--json')
        output = ['-o', name+'.wasm'] if target=='wasm32' else ['--emit-abi',name+'abi','--static-lib','lib'+name+'.a']
        run(1,laser,'build',path,option,'--lean','--release',*output)

def replay(name, code, mutations):
    (work/(name+'.lsrk')).write_text(code)
    run(2,laser,'test',name+'.lsrk','--json')
    for i,(old,new) in enumerate(mutations):
        assert old in code
        path = name+str(i)+'.lsrk'
        (work/path).write_text(code.replace(old,new,1))
        run(2,laser,'test',path,'--json',reject=True)
        report['commands'][-1]['mutation'] = [old,new]

def main():
    code = join('vendor/base/text','vendor/base/number','vendor/base/json','vendor/base/digest','cursor','hash','json','digest')
    if sys.argv[1:]==['bench']:
        build('schema',code)
        return harvest(True)
    generator = code+'\n'+join('codec','emit','typed','validate','generate')
    build('schema',generator,True)
    env['SCHEMA_BINDINGS'] = str(work/'schemaabi/schema.rs')
    (work/'format.json').symlink_to(rust/'plan/tables/format.json')
    run(1,'rustc','--edition=2021',src/'oracle/emit.rs','-L.','-lstatic=schema','-o','emit')
    run(1,'./emit')
    typed = (work/'typed.lsrk').read_text()
    assert typed.count('_read(t:') == 60
    rows = join('../types','rows')+'\n'+typed
    build('rows', rows)
    if sys.argv[1:]==['emit']:
        print(work/'typed.lsrk')
        return
    vectors, row_vectors = harvest().split('// rows')
    replay('tables',rows+'\n'+join('oracle/rows_test')+'\n'+row_vectors,[
        ('j*8','j*7'),('it.back-=1','it.front+=1'),('fresh.rows+=1','fresh.rows+=2'),
        ('cells[p+j]=row[j]','cells[p+j]=0')])
    report['files'].update({'plan/build.rs':1,'plan/build/rows.rs':2})
    if sys.argv[1:]==['rows']: return
    tests = code+'\n'+join('oracle/digest_test')+'\n'
    replay('hashes',tests+vectors,[])
    replay('short',tests+vectors.split('// short')[1],[
        ('s[i+1]==95','s[i+1]==96'),('s[ext]!=116','s[ext]==116'),
        ('n: as_u64(i)','n: as_u64(i)+1'),('FORMAT.SHA256','FORMAT.SHA257'),
        ('hash.read_u32_le(4)','hash.read_u32_le(3)')])
    report['files']['plan/build/digest.rs'] = 2
    report['ok'] = True

try:
    main()
finally:
    if len(sys.argv)==1: (src/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
