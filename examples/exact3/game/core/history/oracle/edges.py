"""Additional edges.rs replay isolated from the production provider closure."""
from pathlib import Path
import subprocess
import os
import native
from join import production
from replay import literal, named_args

here = Path(__file__).resolve().parent


def check(core, group, work, game, flags, laser, run, refresh=False):
    edges = (game / 'core/tests/edges.rs').read_text()
    fixture = edges[edges.index('mod signed {'):edges.index('/// The arguments are set to a NaN')]
    fixture += edges[edges.index('mod unread {'):edges.index('#[test]', edges.index('mod unread {'))]
    fixture += edges[edges.index('thread_local! {', edges.index('mod signed {')):
                     edges.index('/// A resource is replaced,')]
    games = (game / 'core/tests/games/mod.rs').read_text()
    (work / 'games.rs').write_text(games)
    (work / 'blob_cases.rs').write_text((game / 'core/tests/content.rs').read_text() +
                                        (here / 'blob_cases.rs').read_text())
    fixture += (here / 'bell.rs').read_text()
    double = games[games.index('#[derive(Default)]'):games.index('/// The fixture with the double registered')]
    (work / 'double.rs').write_text(double)
    twins = edges[edges.index('    struct Twins;'):edges.index('    let named = |why:')]
    fixture += double + (here / 'sections.rs').read_text().replace('    // TWINS', twins)
    (work / 'edges.rs').write_text(fixture + (here / 'edges.rs').read_text() +
                                   (here / 'changes.rs').read_text())
    run('rustc', *flags, 'edges.rs', '-o', 'edges',
        env=dict(os.environ, CARGO_PKG_NAME='exact-game-core'))
    reference = run('./edges')
    frozen = here / 'edges.txt'
    if refresh:
        frozen.write_text(reference)
    assert frozen.read_text() == reference
    src = production(core, group, replay(reference))
    (work / 'edgecases.lsrk').write_text(src)
    total = native.parity(core, work, laser, 'edgecases.lsrk')
    assert total == len(reference.splitlines())
    run(laser, 'build', 'edgecases.lsrk', '--target=wasm32', '--release', '--lean', '-o', 'tests.wasm')
    assert int(run('node', here / 'wasm-replay.mjs')) == total
    seeds = [('if row.storage==1 or row.width!=shape.len', 'if row.storage==1 or row.width==shape.len'),
             ('+4*as_u32(row.released)', '+3*as_u32(row.released)'),
             ('state.messages=cut.messages','state.messages=0'),
             ('if end!=pos:', 'if end==pos:'),
             ('let slot=gc_history_cap_slot(edit rows:, body: s.body)', 'let slot=GD_NONE'),
             ('canonical>>31', 'canonical>>30'), ('if result==0: used=', 'if result!=0: used='),
             ('if r.code!=0: return GC_HISTORY_NONE', 'if false: return GC_HISTORY_NONE'),
             ('if code==2: slot=GcHistoryResource', 'if code==1: slot=GcHistoryResource'),
             ('queue.count-=used','queue.count-=0'),
             ('return gc_schema_reads(descriptors).code','return 0')]
    for old, new in seeds:
        assert src.count(old) == 1
        (work / 'edgefault.lsrk').write_text(src.replace(old, new))
        p = subprocess.run([laser, 'test', 'edgefault.lsrk', '--native-timeout-ms', '3600000'], cwd=work, text=True,
                           stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        assert p.returncode and 'FAIL test_gc_history_edges_' in p.stdout, p.stdout[-500:]
    return dict(tests=total, wasm=total, mutants=len(seeds), command='./check.sh edges')


def replay(reference):
    fixture = (here / 'edges.lsrk').read_text()
    src = fixture + (here / 'sections.lsrk').read_text() + (here / 'changes.lsrk').read_text()
    src += (here / 'bell.lsrk').read_text()
    names = {'bell': ('bell', 'tap down up ring kind gusts digest late now messages cues'),
             'blob': ('blob', 'id packed accepted save shape wire'),
             'twins': ('twins', 'made loaded'), 'cap': ('double', 'encoded n status at word'),
             'unread': ('unread', 'message'),
             'sign': ('signed', 'bits tick live twin digest saved'),
             'changes': ('changes', 'bits live twin save'),
             'resource': ('resource_case', 'a b forked written first second opened again'),
             'bool': ('uneven', 'byte refused unchanged tick')}
    for i, line in enumerate(reference.splitlines()):
        op, *values = line.split()
        if op in ('bell', 'blob'):
            values = [literal(x[1:]) if x.startswith('x') else x for x in values]
        if op == 'twins':
            values = [literal(x) for x in values]
        if op == 'cap':
            values[0] = literal(values[0])
        if op in ('changes', 'unread'):
            values[-1] = literal(values[-1])
        name, labels = names[op]
        args = named_args(labels, values)
        src += f'pub fn test_gc_history_edges_{i}() -> bool:\n\treturn gc_history_{name}({args})\n'
    return src
