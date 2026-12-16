"""Rebuild the K library, collect pinned Rust answers and replay in scratch."""
import json
import os
import platform
import re
import shlex
import shutil
import subprocess
import sys
from pathlib import Path
import laser_test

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
    if var=='LASER_PIN' and os.getenv('K_PIN'):
        return os.environ['K_PIN']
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
    testing=cmd[:2]==[laser,'test']
    if testing:
        cmd=laser_test.command(laser,cmd[2])
    entry = dict(name=name, command=clean(shlex.join(map(str, cmd))), cwd=clean(str(cwd)))
    steps[str(rung)].append(entry)
    result = subprocess.run(cmd, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.PIPE if testing else subprocess.STDOUT)
    (work/(name+'.log')).write_bytes(result.stdout+(result.stderr or b''))
    text = result.stdout.decode(errors='replace')
    entry['exit'] = result.returncode
    if m := re.search(r'(?:LEAN )?(\d+)/(\d+)(?: CheckIr sites approved by Lean|\))', text):
        entry.update(approved=int(m[1]), residual=int(m[2])-int(m[1]))
    if testing:
        checked=laser_test.report(text,cmd[2],result.returncode)
        entry.update(passed=checked['passed'],tests=checked['passed']+checked['failed'],
                     test_report_version=checked['test_report_version'],status='complete')
        if reject:
            witnesses=laser_test.witnesses(checked)
            entry['refused']=bool(witnesses and len(witnesses)==checked['failed'] and
                all(name.startswith('test_cli_profiles_') for name in witnesses))
            if reject=='wake_json':
                entry['refused']=witnesses==['test_cli_profiles_wake_json'] and entry['tests']==1
            if witnesses: entry['witness']=witnesses[0]
    elif reject and reject.startswith('skipped '):
        entry['refused'] = result.returncode==8 and text.strip()==reject
    elif reject:
        entry['refused'] = result.returncode==7 and text.strip()=='mismatch '+reject
    if (not entry['refused'] if reject else result.returncode):
        failures.append(name)
        entry['output'] = clean(text[-2500:])
        print(entry['output'])
        raise RuntimeError(name)
    return text


def compile_rs(name, link=False, source=None):
    artifacts = [json.loads(l) for l in (work/'rust.log').read_text().splitlines() if l.startswith('{')]
    libs = {a['target']['name']:f for a in artifacts if a.get('reason')=='compiler-artifact'
            for f in a['filenames'] if f.endswith('.rlib')
            and (a['target']['name']!='serde_json' or 'raw_value' in a['features'])}
    cmd = ['rustc','--edition=2024','-O',source if source else work/(name+'.rs') if name in ('bench','harvest','sweep') else oracle/(name+'.rs'),'-o',name]
    for folder in sorted({Path(f).parent for a in artifacts if a.get('reason')=='compiler-artifact'
                          for f in a['filenames'] if f.endswith(('.rlib','.so','.dylib'))}):
        cmd.extend(['-L','dependency='+str(folder)])
    for lib in ['contract','exact_kernel_style','contract_syntax','contract_lower',
                'contract_types','exact_plan_analysis','serde_json','exact_plan']:
        cmd.extend(['--extern',lib+'='+libs[lib]])
    if link:
        cmd += ['-L','native=.', '-l','static='+(link if isinstance(link,str) else 'profiles')]
    (work/(name+'.args')).write_text('\n'.join(map(str,cmd[1:]))+'\n')
    run(2, 'compile_'+name,['rustc','@'+name+'.args'])


def record(name, contents):
    file = oracle/(name+'.tsv')
    # A dash in the last column represents a zero-byte answer.
    if name.startswith('vectors'):
        contents=contents.replace('\t\n','\t-\n')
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


def verify_base(vendor, snapshots):
    # SNAPSHOT records provenance. A later release can carry identical bytes.
    origin=(vendor/'SNAPSHOT').read_text().strip()
    versions=sorted((v for v in snapshots.iterdir() if v.is_dir() and v.name.isdigit()),
                    key=lambda v:int(v.name))
    files=sorted(vendor.glob('*.lsrk'))
    if not versions or not files:
        raise ValueError('missing base snapshots or vendor files')
    latest=versions[-1].name
    for path in files:
        data=path.read_bytes()
        matches=[v.name for v in versions if (v/path.name).is_file() and data==(v/path.name).read_bytes()]
        print(path.name,'matches',*matches)
        if origin not in matches or latest not in matches:
            raise ValueError(f'{path.name} must match both recorded {origin} and latest {latest}')
    return latest


def main():
    if sys.argv[1:] not in ([],['bench']):
        raise SystemExit('usage: ./check.sh [bench]')
    if os.environ.get('K_PIN'):
        assert evidence['compiler_pin']==os.environ['K_PIN']
    if 'KPORT' in os.environ:
        evidence['pin_commands']=['cat $KPORT/exact3-pin','echo $K_PIN' if os.getenv('K_PIN') else 'cat $KPORT/compiler-pin']
    evidence['base_snapshot']=verify_base(root/'vendor/base',root/'../../../base/snapshot')
    evidence['rustc_version']=run(2,'rustc',['rustc','--version']).strip()
    assert evidence['rustc_version'].split()[1] in (rust/'rust-toolchain.toml').read_text()
    run(2,'rust',['cargo','build','--offline','--locked','-p','contract','--lib','--message-format=json'],rust)
    from join import join
    source = join()
    names = re.findall(r'(?m)^(?:pub )?(?:record|const|fn) (\w+)',source)
    assert len(names)==len(set(names)), [n for n in set(names) if names.count(n)>1]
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
    assert {line[0] for line in data.splitlines()}==set('0123456789')
    for kind in '0123456789':
        record('vectors' if kind=='1' else 'vectors'+kind,''.join(l for l in data.splitlines(True) if l.startswith(kind)))
    from replay import traces
    driver=(rust/'contract/cli/src/watch.rs').read_text()
    (work/'driver.rs').write_text(driver[driver.index('pub fn compile_watch('):driver.index('#[cfg(test)]')])
    compile_rs('trace')
    observed=run(2,'trace',['./trace'])
    record('traces',observed)
    replay = columns()+vectors(data,lit)+traces(observed,lit)+(oracle/'protocol.lsrk').read_text()+(oracle/'private.lsrk').read_text()+(oracle/'row_tests.lsrk').read_text()+(oracle/'plain.lsrk').read_text()
    from guards import guards
    replay+=''.join(guards(m,lit) for m in Path('order').read_text().split())
    (work/'tests.lsrk').write_text(source+'\n'+replay)
    run(2,'replay',[laser,'test','tests.lsrk'])
    assert steps['2'][-1]['passed']==replay.count('pub fn test_cli_')
    from wasm import wasm
    assert wasm(work,oracle,laser,run).strip()==f"Wasm {evidence['columns']} {len(data.splitlines())}"
    evidence['wasm'] = dict(columns=evidence['columns'],vectors=len(data.splitlines()))
    for entry in steps['1']:
        assert 'approved' in entry and 'residual' in entry
    src=(oracle/'sweep.rs').read_text().replace('mod terminal;',f'#[path="{rust}/contract/cli/src/terminal.rs"] mod terminal;')
    (work/'sweep.rs').write_text(src)
    harvest=(oracle/'harvest.rs').read_text()
    (work/'result.rs').write_text(harvest[harvest.index('fn result('):harvest.index('fn check(')])
    compile_rs('sweep',True)
    answer=run(2,'sweep',['./sweep'])
    m=re.fullmatch(r'seed (\d+) per_entry (\d+) invalid (\d+)\s*',answer)
    assert m and int(m[2])>=1000000
    evidence['native_sweep']=dict(entries=['terminal_check','watch_check','compile_loaded_watch','check_manifest','handled','picker_check_manifest','watch_plain','watch_paths'],seed=int(m[1]),per_entry=int(m[2]),invalid=int(m[3]))
    from bypass import probe
    evidence['bypasses']=probe(work,rust,oracle,run)
    assert evidence['bypasses']==11
    evidence['rust_answer_bypasses']=sum(t['name'].startswith('skip_') and t['refused'] for t in steps['2'])
    assert evidence['rust_answer_bypasses']==11


if __name__=='__main__':
    try:
        main()
    except Exception as exc:
        if not failures:
            failures.append(clean(repr(exc)))
        raise
    finally:
        if not sys.argv[1:]:
            (work/'diff.json').write_text(json.dumps(evidence,indent=2)+'\n')
