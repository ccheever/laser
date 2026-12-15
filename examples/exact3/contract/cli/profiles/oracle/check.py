"""Rebuild the K library, collect pinned Rust answers and replay in scratch."""
import csv
import json
import os
import platform
import re
import shlex
import shutil
import subprocess
import sys
from pathlib import Path

root = Path.cwd()
oracle = root/'oracle'
rust = Path(os.environ['RUST_TREE']).resolve()
target = Path(os.environ['CARGO_TARGET_DIR']).resolve()
work = target/'profiles'
work.mkdir(parents=True, exist_ok=True)
laser = os.environ['LASER']
os.environ['TMPDIR'] = str(work)
steps = {str(i): [] for i in range(1, 4)}
failures = []


def pin(file, var, cwd):
    if 'KPORT' in os.environ:
        return (Path(os.environ['KPORT'])/file).read_text().strip()
    return os.environ.get(var) or subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=cwd, text=True).strip()


evidence = dict(host=platform.platform(), exact3_pin=pin('exact3-pin','EXACT3_PIN',rust),
                compiler_pin=pin('compiler-pin','LASER_PIN',Path(laser).resolve().parent),
                rungs=steps, failed_steps=failures)


def clean(s):
    for path, name in [(work,'WORK'), (root,'PROFILES'), (rust,'RUST_TREE'),
                       (target,'CARGO_TARGET_DIR'), (laser,'LASER')]:
        s = s.replace(str(path), '$'+name)
    return s


def run(rung, name, cmd, cwd=work, reject=False):
    print(name, flush=True)
    entry = dict(name=name, command=clean(shlex.join(map(str, cmd))), cwd=clean(str(cwd)))
    steps[str(rung)].append(entry)
    result = subprocess.run(cmd, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    (work/(name+'.log')).write_bytes(result.stdout)
    text = result.stdout.decode(errors='replace')
    entry['exit'] = result.returncode
    if m := re.search(r'(\d+)/(\d+) CheckIr sites approved by Lean', text):
        entry.update(approved=int(m[1]), residual=int(m[2])-int(m[1]))
    if m := re.search(r'(\d+)/(\d+) passed \(Native', text):
        entry.update(passed=int(m[1]), tests=int(m[2]))
    if reject:
        entry['refused'] = bool(result.returncode and 'FAIL test_cli_' in text)
    if (not entry['refused'] if reject else result.returncode):
        failures.append(name)
        entry['output'] = clean(text[-2500:])
        print(entry['output'])
        raise RuntimeError(name)
    return text


def compile_rs(name, link=False):
    artifacts = [json.loads(l) for l in (work/'rust.log').read_text().splitlines() if l.startswith('{')]
    libs = {a['target']['name']:f for a in artifacts if a.get('reason')=='compiler-artifact'
            for f in a['filenames'] if f.endswith('.rlib')}
    cmd = ['rustc','--edition=2024','-O',work/(name+'.rs') if name in ('bench','harvest') else oracle/(name+'.rs'),'-o',name]
    for folder in sorted({Path(f).parent for a in artifacts if a.get('reason')=='compiler-artifact'
                          for f in a['filenames'] if f.endswith(('.rlib','.so','.dylib'))}):
        cmd.extend(['-L','dependency='+str(folder)])
    for lib in ['contract','exact_kernel_style','contract_syntax','contract_lower',
                'contract_types','exact_plan_analysis','serde_json','exact_plan']:
        cmd.extend(['--extern',lib+'='+libs[lib]])
    if link:
        cmd += ['-L','native=.', '-l','static=profiles']
    (work/(name+'.args')).write_text('\n'.join(map(str,cmd[1:]))+'\n')
    run(2, 'compile_'+name,['rustc','@'+name+'.args'])


def record(name, contents):
    file = oracle/(name+'.tsv')
    if not file.exists() and os.getenv('PROFILES_CAPTURE')=='1':
        file.write_text(contents)
    if file.read_text()!=contents:
        raise ValueError(name+' differs from pinned Rust')
    evidence[name] = len(contents.splitlines())


def lit(data):
    return 'b"'+''.join(f'\\x{x:02x}' for x in data)+'"'


def columns():
    compile_rs('columns')
    result = run(2,'columns',['./columns'])
    record('columns',result)
    tables = [bytearray([255]*257),bytearray(257),bytearray(333)]
    for line in result.splitlines():
        kind, idx, *codes, _ = line.split('\t')
        for t, code in zip(tables if kind=='style' else tables[2:],codes):
            t[int(idx)] = 255 if code=="4294967295" else int(code)
    tests = ''
    for fn,t in zip(['admission','watch_admits','watch_admits_prop'],tables):
        tests += f'''pub fn test_cli_profiles_{fn}() -> bool:
    facets no_gc, fuel
    let answers={lit(t)}
    for i in 0..<answers.len:
        var expected=as_u32(answers[i])
        if expected==255: expected=0xffffffff
        if cli_{fn}(i)!=expected: return false
    return cli_{fn}(0xffffffff)=={4294967295 if fn=='admission' else 0}
'''
    return re.sub(r'(?m)^ +', lambda m: '\t'*(len(m[0])//4), tests)


def bench():
    shutil.copyfile(oracle/'bench.rs',work/'bench.rs')
    shutil.copyfile(rust/'contract/cli/src/terminal.rs',work/'terminal.rs')
    # Keep include_str!'s original directory context.
    (work/'bench.rs').write_text((work/'bench.rs').read_text().replace('"terminal.rs"', json.dumps(str(rust/'contract/cli/src/terminal.rs'))))
    compile_rs('bench',True)
    import resource
    # Measure the workload process directly, excluding compiler memory.
    proc=subprocess.Popen(['./bench'],cwd=work,stdout=subprocess.PIPE,text=True)
    output=proc.stdout.read()
    _,status,usage=os.wait4(proc.pid,0)
    proc.returncode=os.waitstatus_to_exitcode(status)
    assert proc.returncode==0
    print(output,end='')
    print('Combined process peak RSS (host units)',usage.ru_maxrss)


def main():
    evidence['rustc_version']=run(2,'rustc',['rustc','--version']).strip()
    assert evidence['rustc_version'].split()[1] in (rust/'rust-toolchain.toml').read_text()
    run(2,'rust',['cargo','build','--offline','--locked','-p','contract','--lib','--message-format=json'],rust)
    from join import join
    source = join()
    (work/'profiles.lsrk').write_text(source)
    run(1,'build',[laser,'build','profiles.lsrk','--release','--lean','--emit-abi','abi',
                   '--static-lib','libprofiles.a'])
    if sys.argv[1:]==['bench']:
        return bench()
    from fixtures import prepare
    from replay import replay as vectors
    prepare(rust,oracle,work,[1,3,4])
    compile_rs('harvest')
    data=run(2,'harvest',['./harvest'])
    for kind in sorted(set(line[0] for line in data.splitlines())):
        record('vectors' if kind=='1' else 'vectors'+kind,''.join(l for l in data.splitlines(True) if l.startswith(kind)))
    replay = columns()+vectors(data,lit)
    (work/'tests.lsrk').write_text(source+'\n'+replay)
    run(2,'replay',[laser,'test','tests.lsrk'])
    assert steps['2'][-1]['passed']==replay.count('pub fn test_cli_')
    if os.getenv('PROFILES_DEV')=='1': return
    for name,old,new in csv.reader((oracle/'faults.tsv').open(),delimiter='\t'):
        assert source.count(old)==1,name
        kind={'orientation':'1','terminal':'3','watch':'4','picker':'2'}[name.split('_')[0]]
        subset=''.join(l for l in data.splitlines(True) if l.startswith(kind))
        (work/'fault.lsrk').write_text(source.replace(old,new)+'\n'+vectors(subset,lit))
        run(2,'reject_'+name,[laser,'test','fault.lsrk'],reject=True)
    for fn,old in [('terminal','as_u32(CLI_TERMINAL[row])'),
                   ('watch_style','as_u32(CLI_WATCH_STYLE[row])'),
                   ('watch_prop','as_u32(CLI_WATCH_PROP[row])')]:
        assert source.count(old)==1
        (work/'fault.lsrk').write_text((root/'columns.lsrk').read_text().replace(old,'0')+'\n'+replay.split('pub fn test_cli_profiles_1_')[0])
        run(2,'reject_'+fn,[laser,'test','fault.lsrk'],reject=True)


try:
    main()
except Exception as exc:
    if not failures:
        failures.append(clean(repr(exc)))
    raise
finally:
    if sys.argv[1:]!=['bench']: (root/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
