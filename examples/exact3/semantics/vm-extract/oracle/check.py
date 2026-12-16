"""Build independent Rust and K executables and replay the same interactions."""
from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import sys

from negative import bypass, mutations
from ops import opcode_test
from sweep import verify
from tests import cases

work = Path(sys.argv[1]).resolve()
action = sys.argv[2]
laser = os.environ['LASER']
rust = Path(os.environ['RUST_TREE']).resolve()
crate = rust/'semantics/vm-extract'
target = Path(os.environ['CARGO_TARGET_DIR']).resolve()
assert action in ('bench', 'check')
assert Path('vendor/plan/records.lsrk').read_bytes() == Path('../../plan/shared/records.lsrk').read_bytes()
paths = ['vendor/plan/records.lsrk', 'opcode.lsrk', 'machine.lsrk']
src = '\n'.join(Path(path).read_text() for path in paths)
portable = '\n'.join([src, Path('oracle/replay.lsrk').read_text(),
                     Path('oracle/limits.lsrk').read_text(), opcode_test()])
commands = []
evidence = dict(compiler_pin=os.environ['K_PIN'], rust_pin=os.environ['EXACT3_PIN'],
                host=platform.platform(), commands=commands)
os.environ.pop('VM_TRACE', None)
os.environ['VM_BINDINGS'] = str(work/'native/native.rs')


def run(*cmd, **kw):
    label = ' '.join(map(str, cmd)).replace(str(work), '$WORK').replace(laser, '$LASER')
    label = label.replace(str(target), '$CARGO_TARGET_DIR')
    if not commands or label != commands[-1]:
        commands.append(label)
    p = subprocess.run(cmd, stdout=subprocess.PIPE, text=True, **kw)
    if p.returncode:
        print(p.stdout, file=sys.stderr)
        p.check_returncode()
    return p.stdout


def build_native():
    native = work/'native.lsrk'
    native.write_text(src+'\n'+Path('owner.lsrk').read_text())
    result = json.loads(run(laser, 'build', native, '--owner', 'VmMachine', '--release',
                            '--lean', '--emit-abi', work/'native', '--static-lib', work/'libvm.a', '--json'))
    assert result['verification_mode'] == 'lean4'
    return result


def project(name):
    root = work/name
    root.mkdir()
    manifest = (crate/'Cargo.toml').read_text().replace('../../plan', str(rust/'plan'))
    (root/'Cargo.toml').write_text(manifest)
    # Cargo pruned the pinned workspace lock for this standalone manifest.
    # Reject any package (including transitive ones) outside that workspace.
    def pins(file):
        return set(re.findall(r'^name = "(.+)"\nversion = "(.+)"', file.read_text(), re.M))
    lock = Path('oracle/vm.lock')
    assert pins(lock) - {('vm-extract', '0.1.0')} <= pins(rust/'Cargo.lock')
    shutil.copyfile(lock, root/'Cargo.lock')
    if name == 'reference':
        (root/'src').symlink_to(crate/'src')
    else:
        (root/'src').mkdir()
        shutil.copy(crate/'src/lib.rs', root/'src')
        # Exclude equal and equal_items between the traits, then all machine bodies.
        types = (crate/'src/machine.rs').read_text().split('impl<V, E> Machine<V, E>')[0]
        types = types.split('/// The language')[0]+types[types.index('/// Everything a body'):]
        assert 'pub fn ' not in types
        (root/'src/machine.rs').write_text(types+Path('oracle/adapter/bridge.rs').read_text())
        (root/'build.rs').write_text('fn main(){println!("cargo:rustc-link-search=native={}",'
                                     +json.dumps(str(work))+');println!("cargo:rustc-link-lib=static=vm");}')
    example = root/'examples'/name
    example.mkdir(parents=True)
    shutil.copy('oracle/client.rs', example/'main.rs')
    for file in ['value.rs', 'host.rs']:
        shutil.copy('oracle/'+file, example)
    flags = ['--release', '--offline', '--locked', '--manifest-path', root/'Cargo.toml']
    if action != 'bench':
        log = run('cargo', 'test', *flags)
        counts = re.findall(r'test result: ok. (\d+) passed', log)
        assert counts
        evidence.setdefault('cargo_test_inventory', {})[name] = sum(map(int, counts))
    if name == 'reference' and action != 'bench':
        leaf = root/'examples/leaves'
        leaf.mkdir()
        shutil.copy('oracle/leaves.rs', leaf/'main.rs')
        shutil.copy('oracle/value.rs', leaf)
        leaves = run('cargo', 'run', *flags, '--example', 'leaves')
        assert leaves == Path('oracle/leaves.txt').read_text()
        evidence['leaf_pairs'] = len(leaves.splitlines())
    run('cargo', 'build', *flags, '--example', name)
    exe = work/(name+'_bin')
    shutil.copy(target/'release/examples'/name, exe)
    return exe


def answers(lines):
    # Preserve every input bit. In the answer and post-state only, compare
    # arithmetic NaNs by class because their sign and payload can vary.
    def number(m):
        bits = int(m[1])
        return 'N(NaN)' if bits & 0x7fff_ffff_ffff_ffff > 0x7ff0_0000_0000_0000 else m[0]
    def row(line):
        before, sep, after = line.partition(' => ')
        assert sep
        return before+sep+re.sub(r'N\((\d+)\)', number, after)
    return ''.join(row(line) for line in lines.splitlines(keepends=True))


def counter(stock, adapter):
    rows = []
    for n in [300, 300000]:
        result = {'iterations': n}
        outputs = []
        for name, exe in [('rust', stock), ('adapter', adapter)]:
            commands.append(f'$WORK/{exe.name} counter {n}')
            with subprocess.Popen([exe, 'counter', str(n)], env=dict(os.environ, VM_MEASURE_HANDLES='1'),
                                  stdout=subprocess.PIPE, stderr=subprocess.PIPE) as child:
                _, status, usage = os.wait4(child.pid, 0)
                child.returncode = os.waitstatus_to_exitcode(status)
                err = child.stderr.read().decode()
                assert child.returncode == 0, err
                outputs.append(child.stdout.read())
            result[name+'_peak_bytes'] = usage.ru_maxrss * (1 if sys.platform == 'darwin' else 1024)
            if name == 'adapter':
                slots = re.findall(r'handle slots (\d+) (\d+)', err)
                result['max_slots'] = max(int(v)+int(e) for v,e in slots)
        assert outputs[0] and outputs[0] == outputs[1]
        result['outcome'] = outputs[0].decode().strip()
        rows.append(result)
    assert 0 < rows[1]['max_slots'] <= rows[0]['max_slots'], rows
    return rows


def compare(stock, adapter):
    ops = run(stock, 'ops')
    assert ops == Path('oracle/ops.txt').read_text()
    vectors = answers(run(stock, 'fixed'))
    assert vectors == answers(Path('oracle/vectors.txt').read_text()), 'stock reference drift'
    floats = answers(run(stock, 'floats'))
    assert floats
    vectors += floats
    trace = work/'trace.bin'
    actual = answers(run(adapter, env=dict(os.environ, VM_TRACE=str(trace))))
    if vectors != actual:
        for i, (a, b) in enumerate(zip(vectors.splitlines(), actual.splitlines())):
            if a != b:
                sys.exit(f'case {i}\nRust {a}\nK {b}')
        sys.exit('different case counts')
    packets = trace.read_bytes()
    assert packets == Path('oracle/packets.bin').read_bytes(), 'request or state trace changed'
    reached = set(re.findall(r'^exec Instruction .*?op: (\w+),', vectors, re.M))
    assert reached == {line.split()[1] for line in ops.splitlines()}
    return vectors, dict(
        opcodes=len(reached), cases=len(vectors.splitlines()), float_cases=len(floats.splitlines()),
        by_entry=Counter(row.split()[0] for row in vectors.splitlines()),
        traps=Counter(re.findall(r'=> Err\((\w+)', vectors)),
        packet_sha256=hashlib.sha256(packets).hexdigest())


def replay():
    data = Path('oracle/packets.bin').read_bytes()
    unit = work/'cases.lsrk'
    unit.write_text(portable+cases(data))
    result = json.loads(run(laser, 'test', unit, '--pilot-fuel', '50000000', '--json'))
    entries = result['entries']
    tests = re.findall(r'pub fn (test_\w+)\(', unit.read_text())
    assert result['ok'] and result['passed'] == len(tests) and len(entries) == 1
    assert entries[0]['status'] == 'complete' and entries[0]['path'] == str(unit)
    assert sorted(t['name'] for t in entries[0]['tests'] if t['status'] == 'passed') == sorted(tests)
    assert set(result['arms']) == {'native-o3', 'native-asan-ubsan', 'pilot'}
    summary = {k: result[k] for k in ['passed', 'failed', 'arms', 'pilot_fuel', 'fuel_exhausted']}
    summary['packet_groups'] = sum(t.startswith('test_vm_group_') for t in tests)
    return summary


def wasm():
    unit = work/'portable.lsrk'
    unit.write_text(portable)
    output = work/'vm.wasm'
    try:
        info = json.loads(run(laser, 'build', unit, '--release', '--lean', '--target=wasm32',
                              '-o', output, '--json', stderr=subprocess.PIPE))
    except subprocess.CalledProcessError as error:
        msg = error.stderr or ''
        print(msg, file=sys.stderr)
        if 'wasm32 clang failed' in msg and ('posix_spawn failed' in msg or
                "unable to execute command: Executable \"wasm-ld\" doesn't exist" in msg):
            return dict(status='not run', reason='missing Wasm toolchain')
        raise
    assert info['ok'] and info['verification_mode'] == 'lean4'
    info['sessions'] = int(run('node', 'oracle/wasm.js', output, 'oracle/packets.bin', 'private'))
    del info['out'], info['elapsed_ms']
    return info


def integration():
    manifests = [p for p in rust.rglob('Cargo.toml') if p.parent != crate and
                 re.search(r'vm[-_]extract', p.read_text())]
    return {'other_manifests_naming_vm_extract': [str(p.relative_to(rust)) for p in manifests],
            'rung_3': 'unavailable: no dependent or Rust test cases at the pin'}


evidence['rustc'] = run('rustc', '--version').strip()
evidence['rust_sources'] = {p.name: hashlib.sha256(p.read_bytes()).hexdigest()
                            for p in sorted((crate/'src').glob('*.rs'))}
evidence['scratch_lock_sha256'] = hashlib.sha256(Path('oracle/vm.lock').read_bytes()).hexdigest()
evidence['rung_1'] = build_native()
stock = project('reference')
adapter = project('adapter')
if action == 'bench':
    from bench import bench
    bench(stock, adapter)
    sys.exit()

reference, diff = compare(stock, adapter)
evidence['rung_2'] = diff
diff['counter'] = counter(stock, adapter)
diff['laser_test'] = replay()
diff['wasm'] = wasm()
print(diff, flush=True)
evidence['integration'] = integration()
diff['adapter_bypasses_refused'] = bypass(
    work/'adapter', work, reference, Path('oracle/packets.bin').read_bytes(), run,
    (crate/'src/machine.rs').read_text(), answers)
diff['adapter_entries'] = len(diff['adapter_bypasses_refused'])
diff['k_seed_inputs'], diff['k_seeds_refused'] = mutations(work, portable, run)
diff['k_seed_check'] = 'native C replay of packets, private probes and opcode identities'
print('direct seeds refused', len(diff['k_seeds_refused']), flush=True)
diff['kmutate'] = verify(work)
Path('evidence.json').write_text(json.dumps(evidence, indent=2)+'\n')
print('Verified', diff['cases'], 'Rust cases and', diff['laser_test']['passed'], 'K tests per arm')
