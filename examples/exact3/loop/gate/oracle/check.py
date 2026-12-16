import replay as cases
import ledger_replay
import message
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys

tree = Path(os.environ['RUST_TREE']).resolve()
work = Path(os.environ['CARGO_TARGET_DIR']).resolve()/'gate'
laser = os.environ['LASER']
vectors = Path('oracle/vectors.json')
cargo = ['cargo', 'test', '--offline', '--locked', '-p', 'exact-loop']
commands = []


def run(args, cwd=None, reject=False, **env):
    cmd = ' '.join('laser' if a == laser else str(a) for a in args)
    cmd=cmd.replace(str(Path.cwd())+'/', '').replace(str(work)+'/', '')
    commands.append(cmd)
    p = subprocess.run(args, cwd=cwd or work, env=dict(os.environ, **env), text=True,
                       stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    if (p.returncode != 0) != reject:
        print(p.stdout[-4000:], p.stderr[-4000:])
        raise RuntimeError(cmd)
    return p.stdout


def overlay(kind):
    dest = work/kind
    if not dest.exists():
        shutil.copytree(tree, dest, symlinks=True, ignore=shutil.ignore_patterns('.git', 'target'))
    mod = Path('loop/src/gate.rs')
    (dest/mod).write_bytes((tree/mod).read_bytes())
    return dest, dest/mod


def harvest():
    dest, mod = overlay('stock')
    with mod.open('a') as f:
        f.write('\n'+Path('oracle/harvest.rs').read_text()+Path('oracle/commands.rs').read_text()+Path('oracle/policy.rs').read_text()+Path('oracle/path.rs').read_text()+Path('oracle/answers.rs').read_text())
    obs = work/'observed.json'
    if obs.exists():
        obs.unlink()
    log = run(cargo+['--lib','--','--exact','gate::lo_gate_vectors','gate::lo_gate_commands','gate::lo_gate_policy','gate::lo_gate_paths','gate::lo_gate_answers'], cwd=dest,
              LO_GATE_ANSWERS=str(work/'answers.json'),
              LO_GATE_VECTORS=str(obs), LO_GATE_PATHS=str(work/'paths.json'), LO_GATE_POLICY=str(work/'policy.json'), LO_GATE_COMMANDS=str(work/'commands.json'), CARGO_TARGET_DIR=str(work/'target-stock'))
    assert '5 passed' in log
    paths = Path('oracle/paths.json')
    if not paths.exists() and 'record' in sys.argv:
        shutil.copyfile(work/'paths.json',paths)
    assert paths.read_bytes()==(work/'paths.json').read_bytes()
    policy = Path('oracle/policy.json')
    if not policy.exists() and 'record' in sys.argv:
        shutil.copyfile(work/'policy.json',policy)
    assert policy.read_bytes()==(work/'policy.json').read_bytes()
    ref = Path('oracle/commands.json')
    if not ref.exists() and 'record' in sys.argv:
        shutil.copyfile(work/'commands.json',ref)
    assert ref.read_bytes()==(work/'commands.json').read_bytes()
    if not vectors.exists() and 'record' in sys.argv:
        shutil.copyfile(obs, vectors)
    assert obs.read_bytes() == vectors.read_bytes(), 'oracle changed'


if __name__ == '__main__' and 'record' in sys.argv:
    harvest()
    sys.exit()


def source():
    return ledger_replay.join(Path('order').read_text().splitlines())


def build():
    text = Path('vendor/base/text.lsrk')
    base = sorted(Path('../../base/snapshot').glob('[0-9]*'))[-1]
    assert text.read_bytes()==(base/text.name).read_bytes()
    print('text snapshot',base.name)
    shutil.copy(text,work)
    shutil.copy('../shared/process_output.lsrk',work)
    (work/'gate.lsrk').write_text(source())
    shutil.copyfile('../types.lsrk', work/'types.lsrk')
    info = {}
    for kind, args in [('native',['--static-lib','libgate.a','--emit-abi','abi']),
                       ('wasm32',['--target=wasm32','-o','gate.wasm'])]:
        r = json.loads(run([laser,'build','gate.lsrk','--release','--lean',*args,'--json']))
        assert r['ok'] and r['verification_mode']=='lean4'
        info[kind] = dict(approved=r['lean_approved'], residual=r['lean_total']-r['lean_approved'])
    return info


def link(dest, mod):
    shutil.copyfile(work/'abi/gate.rs', mod.with_name('lo_gate_abi.rs'))
    build_rs = dest/'loop/build.rs'
    build_rs.write_text((tree/'loop/build.rs').read_text().replace('fn main() {', f'''fn main() {{
        println!(r"cargo:rustc-link-search=native={work}");
        println!("cargo:rustc-link-lib=static=gate");'''))
    with mod.open('a') as f:
        f.write('\n#[path="lo_gate_abi.rs"] mod lo_abi;\n')


def bench():
    dest, mod = overlay('bench')
    link(dest, mod)
    with mod.open('a') as f:
        f.write(Path('oracle/bench.rs').read_text())
    log = run(cargo+['--release','--lib','--','--nocapture','--exact','gate::lo_gate_bench'],
              cwd=dest, CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS='true', LO_GATE_VECTORS=str(vectors.resolve()), CARGO_TARGET_DIR=str(work/'target-bench'))
    print(next(line for line in log.splitlines() if 'GATE_BENCH ' in line).split('GATE_BENCH ')[1])


def tests():
    yield from cases.commands()
    yield from cases.policy()
    yield from cases.paths()
    yield from ledger_replay.tests()
    yield from message.tests()
    yield Path('oracle/ledger-extra.lsrk').read_text()
    for i, (tag, name, cpu, measured, result) in enumerate(json.loads(vectors.read_text())):
        assert tag=='stale'
        yield f'pub fn test_lo_gate_{i}() -> bool:\n\treturn lo_gate_stale(name: b"{name}", observed: {cpu}, measured: {measured})=={str(result).lower()}\n'


def replay(program, reject=False):
    (work/'replay.lsrk').write_text(program+'\n'+'\n'.join(tests()))
    r = json.loads(run([laser,'test','replay.lsrk','--json'],reject=reject))
    assert r['entry_errors']==0 and len(r['entries'])==1
    entry, = r['entries']
    assert entry['status']=='complete' and len(r['arms'])==3
    if reject:
        assert r['failed']>0 and not r['ok']
        return r['failed']
    assert r['ok'] and r['failed']==0 and r['passed']==len(entry['tests'])>0
    assert all(t['status']=='passed' for t in entry['tests'])
    return dict(passed=r['passed'],arms=r['arms'])


def main():
    assert __debug__
    info = dict(host=platform.platform(), rust_pin=os.environ['EXACT3_PIN'],
                compiler=os.environ['K_PIN'], rustc=run(['rustc','--version']).strip(),
                laser=run([laser,'--version']).strip(), commands=commands)
    assert info['compiler'] in info['laser']
    pin=(tree/'rust-toolchain.toml').read_text().split('channel = "')[1].split('"')[0]
    assert info['rustc'].startswith('rustc '+pin+' ')
    assert sys.argv[1:] in ([],['bench'])
    if sys.argv[1:]==['bench']:
        build()
        bench()
        return
    try:
        info['rung1']=build()
        harvest()
        info['rung2']=replay(source())
        import verify, differential, integration, sweep, ledger, ledger_sweep, message_sweep, recheck
        info['sweep']=sweep.verify()
        info['ledger_sweep']=ledger_sweep.verify()
        info['message_sweep']=message_sweep.verify()
        info['ledger_supplement']=recheck.verify()
        info['rung2']['ledger']=ledger.run(sys.modules[__name__])
        info['rung2']['message']=message.run(sys.modules[__name__])
        info['rung2']['wasm']=verify.wasm(sys.modules[__name__],info['rung2']['passed'])
        info['rung2']['archived_mutants']=sweep.original['named']
        info['rung2']['generated']=differential.generated(sys.modules[__name__])
        info['dependents']=verify.dependent(sys.modules[__name__])
        info['integration']=integration.run(sys.modules[__name__])
        info['rung3']=False
        info['passed']=True
        print('gate checks complete',info['rung2']['passed'],info['integration']['counts_each'])
    except Exception as exc:
        info['failure']=str(exc)
        raise
    finally:
        Path('evidence.json').write_text(json.dumps(info,indent=2)+'\n')


if __name__=='__main__':
    main()
