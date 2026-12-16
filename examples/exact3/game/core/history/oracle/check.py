"""Reharvest from the reference, then test only joined K and frozen data."""
from concurrent.futures import ThreadPoolExecutor
import hashlib
from adapter.entries import ENTRIES, EXAMPLE
import native
import wire
import bindings
import sdk
from graph import check_graph
import edges
import json
import os
from pathlib import Path
from replay import replay
from join import production
import platform
import re
import shutil
import subprocess
import sys
import tempfile

here = Path(__file__).resolve().parent
group = here.parent
core = Path(os.environ.get('HISTORY_CORE', group.parent)).resolve()
target = Path(os.environ['CARGO_TARGET_DIR']).resolve()
work = Path(tempfile.mkdtemp(prefix='history', dir=target))
laser = os.environ['LASER']
mode = sys.argv[1] if len(sys.argv) > 1 else 'check'
print(work, flush=True)


def run(*cmd, cwd=work, **kwargs):
    p = subprocess.run(cmd, cwd=cwd, text=True, stdout=subprocess.PIPE,
                       stderr=subprocess.STDOUT, **kwargs)
    if p.returncode:
        print(p.stdout[:1200], p.stdout[-500:])
        raise RuntimeError(cmd)
    return p.stdout


def record():
    game = Path(os.environ['RUST_TREE']).resolve() / 'game'
    report = run('cargo', 'build', '--offline', '--locked', '--release', '-p',
                 'exact-game-core', '-p', 'exact-game-drift', '--message-format=json', cwd=game)
    artifacts = [json.loads(row) for row in report.splitlines() if row.startswith('{')]
    def rlib(name):
        lib, = {f for row in artifacts if row.get('target', {}).get('name') == name
                for f in row.get('filenames', []) if f.endswith('.rlib')}
        return lib
    deps = sorted({str(Path(f).parent) for a in artifacts for f in a.get('filenames', [])})
    shutil.copy(game / 'core/examples/physics_baseline.rs', work)
    shutil.copy(here / 'record.rs', work)
    flags = ['--edition=2021', '-O', '-C', 'overflow-checks=yes', '--extern',
             'exact_game_core=' + rlib('exact_game_core'),
             '--extern', 'exact_game_drift=' + rlib('exact_game_drift'),
             *['-Ldependency=' + d for d in deps]]
    if mode in ('edges', 'record-edges', 'check', 'differential'):
        result = edges.check(core, group, work, game, flags, laser, run, mode == 'record-edges')
        (work / 'edges.json').write_text(json.dumps(result))
        if mode in ('edges', 'record-edges'):
            print(result)
            sys.exit()
    if mode == 'bench':
        shutil.copy(here / 'bench.rs', work)
        run('rustc', *flags, '-Lnative=.', '-lstatic=history', 'bench.rs')
        print(run('./bench'), end='')
        sys.exit()
    if mode != 'record':
        shutil.copy(here / 'large.rs', work)
        shutil.copy(here / 'adapter/render.rs', work)
        run('rustc', *flags, '-Lnative=.', '-lstatic=history', 'large.rs')
        large = run('./large').strip()
        (work / 'large-count').write_text(large)
        print('4 GiB action formatted bytes', large, flush=True)
        sim = (game / 'core/src/sim.rs').read_text()
        body = sim[sim.index('    fn unpaused_steps('):sim.index('    /// Runs `n` ticks.')]
        (work / 'overflow.rs').write_text((here / 'overflow.rs').read_text().replace('    // ORIGINAL', body))
        modes = {}
        for checked in ('yes', 'no'):
            for debug in ('yes', 'no'):
                run('rustc', '--edition=2021', '-O', '-Cdebug-assertions=' + debug,
                    '-Coverflow-checks=' + checked, '-Lnative=.', '-lstatic=history', 'overflow.rs')
                modes[f'overflow={checked},debug={debug}'] = int(run('./overflow', checked))
        (work / 'modes.json').write_text(json.dumps(modes))
        print('Overflow comparisons', modes, flush=True)
        shutil.copy(here / 'generated.rs', work)
        run('rustc', *flags, '-Lnative=.', '-lstatic=history', 'generated.rs')
        generated = int(run('./generated'))
        assert generated >= 1_000_000
        (work / 'generated-count').write_text(str(generated))
        print('Seeded Identity, Signed and diagnostic comparisons per entry', generated, flush=True)
    # Extract the fixture bodies verbatim. Each exposing function stays
    # in the original module so its private rows are observable.
    field = (game / 'core/tests/present_cost.rs').read_text()
    field = field[field.index('use exact_game_core::*;'):field.index('#[cfg(debug_assertions)]\nfn cost')]
    scratch = (game / 'core/tests/scratch.rs').read_text().split('#[cfg(debug_assertions)]')[0]
    (work / 'field.rs').write_text(field + """
pub fn record_game() {
    for n in [0u32, 1, 7] {
        crate::registered::<Field>(1, n, n + 4, |s| {
            let mut sum = 0;
            s.world().query::<&Value>().for_each_entity(|_, v| sum += u64::from(v.0));
            sum
        });
    }
}
""")
    (work / 'scratch.rs').write_text(scratch + """
pub fn record_game() {
    for bad in [false, true] {
        crate::registered::<Example>(3, !bad, bad, |s| s.world().resource::<Total>().0);
    }
}
""")
    with (work / 'physics_baseline.rs').open('a') as f:
        f.write('\npub fn record_game() { crate::registered::<Scene>(0, (), (), |_| 0); }\n')
    (work / 'loaded.rs').write_text((game / 'core/tests/content.rs').read_text() +
                                   (here / 'loaded.rs').read_text() + """
pub fn record_game() {
    for bytes in [0, 3, 10] {
        crate::registered::<Ordinary>(2, Args { bytes }, Args { bytes: 42 }, |s| {
            s.world().resource::<Blob>().bytes.iter().map(|&v| u64::from(v)).sum()
        });
    }
}
""")
    (work / 'hooks.rs').write_text((game / 'core/tests/boundary.rs').read_text() + (here / 'hooks.rs').read_text())
    initial = (game / 'core/tests/content_initialisers.rs').read_text()
    bodies = initial[:initial.index('macro_rules! refused')] + initial[
        initial.index('struct Computed<const'):initial.index('#[test]\nfn computed_makers_use')]
    (work / 'initial.rs').write_text(bodies + (here / 'initial.rs').read_text())
    shutil.copy(here / 'games.rs', work)
    (work / 'poison.rs').write_text((game / 'core/tests/poison.rs').read_text() +
                                    (here / 'interruptions.rs').read_text() +
                                    (here / 'retries.rs').read_text() +
                                    (here / 'adapter/scenario.rs').read_text())
    run('rustc', *flags, 'record.rs', '-o', 'record',
        env=dict(os.environ, CARGO_PKG_NAME='exact-game-core'))
    (work / 'scenario.txt').write_text(run('./record', 'scenario'))
    return run('./record')


def parity(src):
    (work / 'tests.lsrk').write_text(src)
    return native.parity(core, work, laser, 'tests.lsrk')


def pin(name):
    if name == 'compiler' and 'K_PIN' in os.environ:
        return os.environ['K_PIN']
    if 'KPORT' in os.environ:
        f = Path(os.environ['KPORT']) / (name + '-pin')
        if f.exists():
            return f.read_text().strip()
    return os.environ[name.upper() + '_PIN']


selected_sdk = sdk.select(work, laser)
wire_hash = wire.verify()
print("Game Data wire SHA-256", wire_hash, flush=True)
src = production(core, group)
compiler_hash = hashlib.sha256(Path(laser).read_bytes()).hexdigest()
(work / 'history.lsrk').write_text(src)
frozen = here / 'vectors.txt'
if mode == 'replay':
    parity(src + replay(frozen.read_text()))
    sys.exit()
if mode in ('edges', 'record-edges'):
    record()
if mode == 'record':
    frozen.write_text(record())
    sys.exit()
assert mode in ('check', 'build', 'bench', 'differential')
lean = {}
for arch in ('native64', 'wasm32'):
    args = ['history.lsrk', '--lean', '--target=' + arch]
    data = json.loads(run(laser, 'verify', *args, '--json'))
    assert data['ok'] and data['verification_mode'] == 'lean4' and data['lean_certify_ok']
    approved = data['lean_approved_sites']
    lean[arch] = dict(approved=approved, residual=data['lean_total_sites'] - approved)
    output = ['--emit-abi', 'abi', '--static-lib', 'libhistory.a'] if arch == 'native64' else ['-o', 'history.wasm']
    run(laser, 'build', *args, '--release', *output)
bindings.install(work / 'abi/history.rs')
print(lean)
if mode == 'build':
    sys.exit()
vectors = record()
assert vectors == frozen.read_text()
(work / 'vectors.txt').write_text(vectors)
wasm = int(run('node', here / 'wasm.mjs'))
tests = replay(vectors)
count = parity(src + tests)
run(laser, 'build', 'tests.lsrk', '--lean', '--release', '--target=wasm32', '-o', 'tests.wasm')
wasm_replay = int(run('node', here / 'wasm-replay.mjs'))
assert wasm_replay == count
print('Wasm replay', wasm_replay, 'production ABI', wasm)
if mode == 'check':
    imported = check_graph(core, group, work, laser)
    assert imported == count + json.loads((work / 'edges.json').read_text())['tests']
    print('Three-arm graph parity', imported, flush=True)
    print('Running unmodified core and Drift tests alongside the mutation suite', flush=True)
    pool = ThreadPoolExecutor(max_workers=1)
    adapter = pool.submit(run, 'bash', here / 'adapter/test.sh', work)
mutations = [('if not same and serial==GC_HISTORY_NONE: return GC_HISTORY_FULL', ''),
             ('if s.revision==GC_HISTORY_NONE: return GC_HISTORY_FULL', ''),
             ('if not gc_history_pin(edit pins:, c: source): return false', 'if false: return false'),
             ('job.phase!=2 or job.boundary.taken', 'job.phase!=2 and job.boundary.taken'),
             ('job.outgoing=gc_history_retire(job.candidate.state)', 'job.outgoing=gc_history_retire(gc_history_empty())'),
             ('if index==rank:', 'if index!=GD_NONE:'),
             ('folded=plan.folded\n\tqueue.count-=', 'folded=false\n\tqueue.count-='),
             ('view.reset=true','view.reset=false'),
             ('if not callback: return 1','if false: return 1'),
             ('if i==stop:', 'if false:'),
             ('let ready=count==live.len', 'let ready=count<=live.len'),
             ('if cp.live or target.count!=0: return false', 'if false: return false'),
             ('reg=next\n\targs=root', 'reg=next\n\targs.current=root.current'),
             ('pass.posed=revision', 'pass.posed=0'),
             ("if status!=1: return status\n\treturn 1", "if status==0: return status\n\treturn 1"),
             ("frozen: boundary.frozen, tick: boundary.tick", "frozen: boundary.frozen, tick: 0"),
             ("slots[at+7]=item.token", "slots[at+7]=0"),
             ('if saved.game!=state.game or state.count!=saved.count:', 'if state.count!=saved.count:'),
             ('edit rows: world, args: args.current)', 'edit rows: world, args: args.setup)'),
             ('if status!=1: return status\n\tvar none:', 'if status!=1: sim.poison=0\n\tvar none:'),
             ('return gc_calls_view(game:, anchor:,', 'return gc_calls_view(game:, anchor: true,'),
             ('word: 60,', 'word: 59,'), ('as_u64(ticks)', 'as_u64(ticks)+%1'),
             ('through>=now', 'through>now'), ('tick<confirmed', 'tick<=confirmed'),
             ('cost>GC_HISTORY_NONE-bytes', 'cost>=GC_HISTORY_NONE-bytes'),
             ('tag==7: return gd_copy', 'tag==12: return gd_copy'),
             ('saved==edits', 'saved!=edits'), ('left<=2', 'left<2'),
             ('if store: return 2', 'if store: return 1'),
             ('if staged or sealed', 'if staged and sealed'),
             ('s.edit_serial+=1', 's.edit_serial+=2'),
             ('job.old.next!=13', 'job.old.next!=12'),
             ('pins[old.slot]-1', 'pins[old.slot]-0'),
             ('s.poison=3', 's.poison=0'),
             ('delivery.through=plan.through', 'delivery.through=0'),
             ('job.published+=1', 'job.published+=2'),
             ('folded=folded or paused', 'folded=paused'),
             ('job.quarantined or h.generation==0', 'job.quarantined and h.generation==0'),
             ('s.quarantined or s.poison!=1', 's.quarantined and s.poison!=1'),
             ('if s.fork: return true', 'if true: return true'),
             ('if i==2: return c.args', 'if i==2: return c.queued'),
             ('if phase==5 and not recording', 'if phase==5 and recording'),
             ('if phase==8: return 9', 'if phase==8: return 10'),
             ('prior: u64) -> u64:\n\tvar serial=prior', 'prior: u64) -> u64:\n\tvar serial: u64=0'),
             ('if src.len>16: return GcHistoryIdentityRead', 'if src.len>=16: return GcHistoryIdentityRead'),
             ('if code>=3 and code<=5:', 'if code>3 and code<=5:'),
             ('checked and backlog>GC_HISTORY_NONE-n', 'checked and backlog>=GC_HISTORY_NONE-n'),
             ('if checked and tick==GC_HISTORY_NONE: return GcHistoryClock', 'if checked and tick!=GC_HISTORY_NONE: return GcHistoryClock')]
mutations.append(('old=next\n\treturn changed', 'old=live\n\treturn changed'))
mutations.append(('return f.receipt_len','return f.text_len'))
mutations.extend([
    ('if decoded.code!=0: return false', 'if decoded.code==0: return false'),
    ('let opt=gc_build_node(tag: 4', 'let opt=gc_build_node(tag: 3'),
    ('logic: source.logic, content: source.content, current_logic:', 'logic: source.content, content: source.logic, current_logic:'),
    ('if id.generation!=0: dest=staged', 'if id.generation==0: dest=staged'),
    ('loan.word=saved.word', 'loan.word=0'),
    ('return gc_roots_window(state:, edit slots:, id:, trace: cp.trace)', 'return true'),
    ('if not complete: return false', 'if false: return false'),
    ('frame.cleared=view.emptied', 'frame.cleared=0'),
    ('keep: fault==14', 'keep: false'),
    ('if row.tag!=6: continue', 'if row.tag==6: continue'),
    ('let owner=candidate.source','let owner: u64=0'),
    ('game: expected_game, expected:, delivery:, rows:, bytes:', 'game: expected_game, expected:, delivery: true, rows:, bytes:'),
    ('if request:\n\t\tlet code=gc_maker_check', 'if false:\n\t\tlet code=gc_maker_check'),
    ('if step.stage==1:', 'if step.stage==2:'),
    ('if seeded: cursor=0', 'if seeded: cursor=through'),
    ('edit item: queued)', 'edit item: live)'),
    ('if b==2:\n\t\tlet undo=gc_seal_release', 'if false:\n\t\tlet undo=gc_seal_release'),
    ('edit item: displaced)', 'edit item: dst)'),
])
# A3 exchanged the checkpoint and confirmed ticks. Equal ticks alone
# cannot detect the change, so use the unequal Rust observations too.
start = src.index('var p=gd_copy(edit dst:, at: 0, src: b"a checkpoint at tick ")')
original = src[start:src.index('return gd_copy', start)]
swapped = original.replace('n: a)', 'n: tmp)').replace('n: b)', 'n: a)').replace('n: tmp)', 'n: b)')
assert swapped != original
mutations.append((original, swapped))
for old, new in mutations:
    body = src
    checks = tests
    assert body.count(old) == 1, old
    print('Mutating', old, flush=True)
    (work / 'mutant.lsrk').write_text(body.replace(old, new) + checks)
    p = subprocess.run([laser, 'test', 'mutant.lsrk', '--native-timeout-ms', '3600000'], cwd=work, text=True,
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    (work / ('fault' + str(mutations.index((old, new))) + '.log')).write_text(p.stdout)
    assert p.returncode and 'FAIL test_gc_' in p.stdout, p.stdout[-500:]
evidence = dict(exact3=pin('exact3'), compiler=pin('compiler'), rustc=run('rustc', '--version').strip(),
                host=platform.platform(), sdk=Path(selected_sdk).name if selected_sdk else None, wire_sha256=wire_hash, laser_sha256=compiler_hash, source=hashlib.sha256(src.encode()).hexdigest(),
                rung1=dict(command='laser verify --lean and laser build --lean --release', targets=lean),
                rung2=dict(command='./check.sh (cargo build --offline --locked --release, rustc -O, laser test, node wasm.mjs and wasm-replay.mjs)',
                           tests=count, vectors=len(vectors.splitlines()), wasm=wasm_replay,
                           wasm_physics=wasm, mutants=len(mutations),
                           edges=json.loads((work / 'edges.json').read_text()),
                           large_action_bytes=(work / 'large-count').read_text(),
                           overflow_modes=json.loads((work / 'modes.json').read_text()),
                           generated_entries=['identity_read', 'identity_write', 'signed_arg', 'display', 'cap_read', 'fragment', 'mail_plan',
                                              *[op + '_' + kind for kind in ('unit', 'bool', 'u32', 'u64', 'f32', 'f64')
                                                for op in ('decode', 'encode')]],
                           generated_per_entry=int((work / 'generated-count').read_text())))
if mode == 'check':
    evidence['rung2']['imports'] = imported
    integration_log = adapter.result()
    pool.shutdown()
    print(integration_log)
    assert 'adapter physics ' + str(wasm) in integration_log
    integration = {'physics': wasm, 'command': 'cargo test --offline --locked -p <package> in adapter scratch copy'}
    content, = [line for line in integration_log.splitlines() if line.startswith('Content wasm32 probe ')]
    integration['content'] = content
    assert (work / 'entries').read_text().splitlines() == ENTRIES
    entries = ENTRIES + [EXAMPLE]
    integration['required_entries'] = len(entries)
    rejected = re.findall(r'^Rejected native bypass (\w+)$', integration_log, re.M)
    assert sorted(entries) == sorted(rejected)
    integration['bypasses_rejected'] = rejected
    integration.update(json.loads((work / 'suites.json').read_text()))
    log = (work / 'exact-game-core.log').read_text()
    integration['edges'] = len(re.findall(r'^test edges::.* \.\.\. ok$', log, re.M))
    poison = log.split('Running tests/poison.rs', 1)[1].split('test result: ok.', 1)[1]
    integration['poison'] = int(poison.split()[0])
    assert integration['edges'] and integration['poison']
    assert integration['exact-game-core']['passed'] and integration['exact-game-drift']['passed']
    integration['bun'] = (work / 'bun-version').read_text().strip()
    evidence['rung3'] = integration
assert hashlib.sha256(Path(laser).read_bytes()).hexdigest() == compiler_hash
assert src == production(core, group)
out = group if mode == 'check' else work
(out / 'evidence.json').write_text(json.dumps(evidence, indent=2) + '\n')
