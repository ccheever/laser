from pathlib import Path
import hashlib
import json
import os
import platform
import re
import subprocess
import sys

here = Path.cwd()
core = here.parent
work = Path(os.environ['TMPDIR']).resolve()
laser = os.environ['LASER']
mode = sys.argv[1]
assert mode in ('build', 'check', 'bench')


def run(*args, cwd=work):
    return subprocess.check_output(args, cwd=cwd, text=True)


def manifest(path):
    return ''.join((path.parent.parent / name if path.parent.name == 'base' else path.parent / name).read_text() + '\n'
                   for name in path.read_text().splitlines() if name and not name.startswith('#'))


def digest(file):
    return hashlib.sha256(file.read_bytes()).hexdigest()


prelude = manifest(core/'base/join') + manifest(core/'base/data.join')
math = here/'vendor/math'
for f in [math/'types.lsrk', math/'shader_fns.lsrk', math/'shaders/mix.def']:
    assert f.read_bytes() == (core.parent/'math'/f.relative_to(math)).read_bytes()
# Only the text operations. The floating-point min/max prelude needs
# a target-specific tie rule and is not used by the shader compiler.
shader = (math/'shader_fns.lsrk').read_text()
(work/'compose.lsrk').write_text(prelude + (math/'types.lsrk').read_text()
                                 + shader[shader.index('// Byte lengths'):]
                                 + (here/'oracle/compose.lsrk').read_text())
run(laser, 'build', 'compose.lsrk', '--lean', '--release', '--target=wasm32', '-o', 'compose.wasm')
run('node', here/'oracle/compose.mjs')
assert (work/'track.lsrk').read_bytes() == (here/'track.lsrk').read_bytes()
# The lead's standalone adapter also routes chance and compact sections.
source = prelude + (core/'delivery/loan.lsrk').read_text() + manifest(here/'join')
(work/'integration.lsrk').write_text(source)
pin = re.search(r'git=([a-f0-9]{40})', run(laser, '--version'))[1]
proof = {}
for target in ['native64', 'wasm32']:
    result = run(laser, 'verify', 'integration.lsrk', '--lean', '--target='+target, '--json')
    (work/(target+'.json')).write_text(result)
    v = json.loads(result)
    assert v['ok'] and v['lean_certify_ok'] and v['verification_mode'] == 'lean4'
    proof[target] = dict(approved=v['lean_approved_sites'], residual=v['lean_total_sites']-v['lean_approved_sites'])
    flags = ['--emit-abi', 'abi', '--static-lib', 'libintegration.a'] if target == 'native64' else ['-o', 'integration.wasm']
    print(run(laser, 'build', 'integration.lsrk', '--lean', '--release', '--target='+target, *flags)[:240])
if mode == 'build':
    sys.exit()

game = Path(os.environ['RUST_TREE']).resolve()/'game'
target = Path(os.environ['CARGO_TARGET_DIR']).resolve()
cargo = ['cargo', 'build', '--offline', '--locked', '--release', '-p', 'exact-game-core', '-p', 'exact-game-drift', '--message-format=json']
artifacts = run(*cargo, cwd=game)
dirs = {Path(f).parent for row in artifacts.splitlines() for f in json.loads(row).get('filenames', [])}
flags = ['rustc', '--edition=2021', '-O', '-C', 'overflow-checks=yes']
flags.extend('-Ldependency='+str(d) for d in sorted(dirs))
for lib in ['exact_game_core', 'exact_game_drift']:
    flags.extend(['--extern', f'{lib}={target}/release/lib{lib}.rlib'])
from native import probes, omissions
fuzz = probes(work, flags, mode=='bench')
if mode=='bench':
    sys.exit()
run(*flags, here/'oracle/vectors.rs', '-o', 'vectors')
inputs = set()
for name in ['games/mod', 'slice', 'measure_lists']:
    inputs.update(re.findall(r'(?:Tick|Player)\((\d+)\)', (game/f'core/tests/{name}.rs').read_text()))
vectors = run('./vectors', *sorted(inputs))
(work/'numbers.tsv').write_text(vectors)
assert (work/'track.wgsl').read_bytes() == (work/'rust.wgsl').read_bytes() == (here/'oracle/track.wgsl').read_bytes()
assert vectors == (here/'oracle/numbers.tsv').read_text()

from replay import cases
tests = '\n'.join(cases(here/'oracle'))+'\n'
# Formatter vectors have their own module and sweep. Keep the number
# replay independent so that its original faults remain reproducible.
(work/'test.lsrk').write_text(source.replace((here/'debug.lsrk').read_text()+'\n','')+tests)
report = json.loads(run(laser, 'test', 'test.lsrk', '--json'))
assert report['ok'] and report['test_report_version'] == 2
assert [(e['path'],e['status']) for e in report['entries']] == [('test.lsrk','complete')]
assert report['passed'] == tests.count('pub fn test_gc_')
evidence = dict(compiler_pin=pin, exact3_pin=os.environ['EXACT3_PIN'], host=platform.platform(),
                rustc=run('rustc', '--version').strip(), rungs={
                    '1': dict(commands=['laser verify integration.lsrk --lean --target=TARGET --json',
                                        'laser build integration.lsrk --lean --release --target=TARGET'], **proof),
                    '2': dict(commands=[' '.join(cargo), 'laser test test.lsrk --json'],
                              rejected_skips=omissions(work,flags), generated=fuzz, vectors=len(vectors.splitlines()), passed=report['passed'])})
from sweep import sweep
evidence['rungs']['2']['mutation_sweep'] = sweep(work,pin,prelude,tests)
assert pin == re.search(r'git=([a-f0-9]{40})',run(laser,'--version'))[1]
from acceptance import run as accept, wasm
evidence['rungs']['2']['wasm']=wasm(work,laser,'test',report['passed'])
evidence['compiler_sha256']=digest(Path(laser))
evidence['lean_checker_sha256']=digest(Path(os.environ['LASER_LEAN_CHECK']))
detail, suites = accept(work,game,core,flags,prelude,laser)
evidence['rungs']['2']['fixtures']=detail
import formatter
evidence['rungs']['2']['formatter']=formatter.run(work,core,flags,laser,pin)
import callbacks
evidence['rungs']['2']['callbacks']=callbacks.run(work,game,core,flags,laser,pin)
import flight
evidence['rungs']['2']['drift']=flight.run(work,core,flags,prelude,laser,pin)
from contracts import finish
finish(work,core,flags,prelude,laser,evidence['rungs']['2'])
evidence['rungs']['3']=dict(suites=suites,complete=not suites['development']['failures'])
assert pin == re.search(r'git=([a-f0-9]{40})',run(laser,'--version'))[1]
receipt = json.dumps(evidence, indent=2)+'\n'
(work/'evidence.json').write_text(receipt)
print(receipt)
