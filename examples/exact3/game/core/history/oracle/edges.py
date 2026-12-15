"""Additional edges.rs replay isolated from the production provider closure."""
from pathlib import Path
import subprocess
from join import production
from replay import named_args

here = Path(__file__).resolve().parent


def check(core, group, work, game, flags, laser, run, refresh=False):
    edges = (game / 'core/tests/edges.rs').read_text()
    fixture = edges[edges.index('mod signed {'):edges.index('/// The arguments are set to a NaN')]
    (work / 'edges.rs').write_text(fixture + (here / 'edges.rs').read_text())
    run('rustc', *flags, 'edges.rs', '-o', 'edges')
    reference = run('./edges')
    frozen = here / 'edges.txt'
    if refresh:
        frozen.write_text(reference)
    assert frozen.read_text() == reference
    src = production(core, group, replay(reference))
    (work / 'edgecases.lsrk').write_text(src)
    log = run(laser, 'test', 'edgecases.lsrk', '--target=native64')
    print(log[-250:], flush=True)
    total = len(reference.splitlines())
    assert total and f'{total}/{total} passed' in log
    run(laser, 'build', 'edgecases.lsrk', '--target=wasm32', '--release', '--lean', '-o', 'tests.wasm')
    assert int(run('node', here / 'wasm-replay.mjs')) == total
    seeds = [('canonical>>31', 'canonical>>30'), ('if result==0: used=', 'if result!=0: used=')]
    for old, new in seeds:
        assert src.count(old) == 1
        (work / 'edgefault.lsrk').write_text(src.replace(old, new))
        p = subprocess.run([laser, 'test', 'edgefault.lsrk'], cwd=work, text=True,
                           stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        assert p.returncode and 'FAIL test_gc_history_edges_' in p.stdout, p.stdout[-500:]
    return dict(tests=total, wasm=total, mutants=len(seeds), command='./check.sh edges')


def replay(reference):
    fixture = (here / 'edges.lsrk').read_text()
    src = fixture
    names = {'sign': ('signed', 'bits tick live twin digest saved'),
             'bool': ('uneven', 'byte refused unchanged tick')}
    for i, line in enumerate(reference.splitlines()):
        op, *values = line.split()
        name, labels = names[op]
        args = named_args(labels, values)
        src += f'pub fn test_gc_history_edges_{i}() -> bool:\n\treturn gc_history_{name}({args})\n'
    return src
