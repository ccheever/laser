"""oracle_turns: support.lsrk under Lean on native64 and wasm32, its tests
on every native arm and on Wasm, a differential against the unmodified
web/tests/support/script_bytes.rs and collections.rs, and seeded faults
that the tests or the differential must refuse."""
import json
import os
from pathlib import Path
import platform
import shlex
import shutil
import subprocess

env = os.environ
work = Path(env['TMPDIR'])
laser = env['LASER']
rust = Path(env.get('RUST_TREE') or env['EXACT3_BASE'])
here = Path.cwd()
evidence = dict(compiler_pin=env.get('K_PIN') or env['LASER_PIN'], rust_pin=env.get('EXACT3_PIN'),
                host=platform.platform(), failures=[], commands=[])
# (label, good, bad): the good text occurs exactly once in support.lsrk.
FAULTS = [
    ('script open', 'let piece=at+7', 'let piece=at+8'),
    ('empty body', 'if stop>close+1:', 'if stop>=close+1:'),
    ('body start', 'dst[n*2]=close+1', 'dst[n*2]=close'),
    ('close before next', 'let stop=web_turns_find(s: html.take(end), from: close+1, want: b"</script>")',
     'let stop=web_turns_find(s: html, from: close+1, want: b"</script>")'),
    ('missing gt', 'if close==WEB_TURNS_NONE: return -2', 'if close==WEB_TURNS_NONE: return as_i64(n)'),
    ('excess count', 'if sizes.len>ceilings.len:', 'if sizes.len>=ceilings.len:'),
    ('size compare', 'if sizes[i]>ceilings[i]:', 'if sizes[i]>=ceilings[i]:'),
    ('script ordinal', 'x: as_u64(i)+1', 'x: as_u64(i)'),
    ('decimal digit', 'digits[19-i]=as_u8(48+v%10)', 'digits[19-i]=as_u8(49+v%10)'),
    ('length byte', 'dst[start+1]=as_u8((len/256)%256)', 'dst[start+1]=as_u8(len%256)'),
    ('dot component', 'if j-i==1 and p[i]==46:', 'if j-i==1 and p[i]==47:'),
    ('leading dot', '\tif ca!=cb: return false\n', '\n'),
    ('root', '\tif ra!=rb: return false\n', '\n'),
    ('component length', '\t\tif la!=sb[1]-sb[0]: return false\n', '\n'),
    ('port id', 'if id.len!=want.len or not id.eq_at(0, want): return false',
     'if not web_turns_at(s: id, at: 0, want:): return false'),
    ('second source', 'b"apps/notebook-auth/app.contract"', 'b"apps/notebook-auth/app.contracts"'),
]


def clean(text):
    for k in ('LASER', 'TMPDIR', 'CARGO_TARGET_DIR', 'LASER_CACHE_DIR', 'EXACT3_BASE'):
        if k in env:
            text = text.replace(env[k], '$'+k).replace(str(Path(env[k]).resolve()), '$'+k)
    return text.replace(str(here), '$GROUP')


def run(*cmd, cwd=None, extra=None):
    label = clean(shlex.join(map(str, cmd)))
    evidence['commands'].append(label)
    print(label[:140], flush=True)
    p = subprocess.run(list(map(str, cmd)), capture_output=True, text=True, cwd=cwd,
                       env={**env, **(extra or {})})
    if p.returncode:
        raise RuntimeError(clean(label+'\n'+p.stdout[-3000:]+p.stderr[-3000:]))
    return p.stdout


def test(folder):
    cmd = [laser, 'test', str(folder/'support_tests.lsrk'), '--json', '--native-timeout-ms', '3600000']
    p = subprocess.run(cmd, capture_output=True, text=True)
    evidence['commands'].append(clean(shlex.join(cmd)))
    result = json.loads(p.stdout)
    entries = result.get('entries', [])
    if (result.get('test_report_version') != 2 or len(entries) != 1
            or entries[0]['status'] != 'complete' or result.get('entry_errors')):
        raise RuntimeError(clean(f'incomplete laser test run (exit {p.returncode}): '
                                 + json.dumps({k: result.get(k) for k in ('entry_errors', 'entries')})[:3000]))
    result['exit'] = p.returncode
    return result


def harness():
    """The cargo package of oracle/differential.rs, linked to the K
    library in work/abi."""
    pkg = work/'differential'
    (pkg/'src').mkdir(parents=True, exist_ok=True)
    (pkg/'Cargo.toml').write_text(f'''[package]
name = "turns-differential"
version = "0.0.0"
edition = "2021"
publish = false

[dependencies]
brotlic = "0.8.4"
exact-diag = {{ path = "{rust/'diag'}" }}

[workspace]
''')
    lock = rust/'Cargo.lock'
    if not (pkg/'Cargo.lock').exists():
        shutil.copyfile(lock, pkg/'Cargo.lock')
    (pkg/'build.rs').write_text(f'''fn main() {{
    println!("cargo:rustc-link-search=native={work/'abi'}");
    println!("cargo:rustc-link-lib=static=support");
    println!("cargo:rerun-if-changed={work/'abi'/'libsupport.a'}");
}}
''')
    main = (here/'oracle'/'differential.rs').read_text()
    (pkg/'src'/'main.rs').write_text(main.replace('@RUST@', str(rust)).replace('@ABI@', str(work/'abi')))
    return pkg


def differential(folder):
    abi = work/'abi'
    if abi.exists():
        shutil.rmtree(abi)
    abi.mkdir()
    run(laser, 'build', folder/'support.lsrk', '--release', '--lean', '--static-lib', abi/'libsupport.a', '--emit-abi', abi)
    pkg = harness()
    cmd = ['cargo', 'run', '--release', '--offline', '--quiet', '--manifest-path', str(pkg/'Cargo.toml')]
    evidence['commands'].append(clean(shlex.join(cmd)))
    p = subprocess.run(cmd, capture_output=True, text=True,
                       env={**env, 'CARGO_TARGET_DIR': str(work/'differential-target'),
                            'TURNS_SCRATCH': str(work/'docs')})
    return p


def main():
    row = evidence['support.lsrk'] = {}
    for target in ('native64', 'wasm32'):
        data = json.loads(run(laser, 'verify', 'support.lsrk', '--lean', '--target='+target, '--json'))
        assert data['ok'] and data['lean_certify_ok'] and data['verification_mode'] == 'lean4', data
        row[target] = dict(approved=data['lean_approved_sites'],
                           residual=data['lean_total_sites']-data['lean_approved_sites'])
    result = test(here)
    declared = Path('support_tests.lsrk').read_text().count('pub fn test_')
    assert result['ok'] and result['exit'] == 0 and result['passed'] == declared and result['failed'] == 0, result
    assert result['arms'] == ['native-o3', 'native-asan-ubsan', 'pilot'], result['arms']
    row.update(tests=result['passed'], arms=result['arms'])
    wasm = work/'support_tests.wasm'
    run(laser, 'build', 'support_tests.lsrk', '--release', '--lean', '--target=wasm32', '-o', wasm)
    row['wasm_tests'] = int(run('node', '../shared/oracle/wasm.mjs', wasm, str(declared)))
    assert row['wasm_tests'] == declared
    p = differential(here)
    if p.returncode:
        raise RuntimeError(clean('differential failed on the unchanged K\n'+p.stdout[-2000:]+p.stderr[-3000:]))
    row['differential'] = json.loads(p.stdout.strip().splitlines()[-1])
    print('differential', row['differential'], flush=True)
    source = Path('support.lsrk').read_text()
    seeded = work/'seeded'
    row['refused'] = {}
    for label, good, bad in FAULTS:
        assert source.count(good) == 1, (label, good)
        if seeded.exists():
            shutil.rmtree(seeded)
        seeded.mkdir()
        for other in Path('.').glob('*.lsrk'):
            shutil.copyfile(other, seeded/other.name)
        (seeded/'support.lsrk').write_text(source.replace(good, bad))
        refused = test(seeded)
        if not refused['ok'] and refused['exit'] == 1 and refused['failed'] > 0:
            row['refused'][label] = 'tests'
            continue
        d = differential(seeded)
        assert d.returncode == 1 and 'MISMATCH' in d.stderr, (label, 'survived', d.returncode, d.stderr[-500:])
        row['refused'][label] = 'differential'
    # Leave the unchanged library in work/abi for later runs.
    differential(here)
    print('support.lsrk', row['tests'], 'tests,', row['wasm_tests'], 'on wasm,', len(row['refused']), 'faults refused', flush=True)


try:
    main()
except Exception as error:
    evidence['failures'].append(clean(str(error) or repr(error)))
    raise
finally:
    Path('evidence.json').write_text(json.dumps(evidence, indent=2)+'\n')
