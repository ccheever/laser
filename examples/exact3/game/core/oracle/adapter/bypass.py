"""Refuse a skipped K call at each lead adapter binding in a separate executable."""
from pathlib import Path
import json
import os
import re
import shutil
import subprocess
import sys

here = Path(__file__).resolve().parent
world = here.parents[1] / 'world/oracle'
out = Path(sys.argv[1]).resolve()
game = out / 'integrated/game'
src = game / 'core/src'
work = out / 'bypass'
work.mkdir()
os.chdir(work)
os.environ['CARGO_PKG_NAME'] = 'exact-game-core'
# Derive the required calls from the lead adapter, independently of
# which paths happen to be exercised by the current test executable.
sites = set()
# Include Store and future providers. An alias of a lowercase entry
# still counts when the adapter takes its address before calling it.
for file in [*here.glob('*.rs'), *here.glob('*.py')]:
    sites.update(re.findall(r'gc::([a-z]\w*)\b', file.read_text()))
assert {'gs_allocator_matches', 'gs_listed_slot'} <= sites
abi = (out/'combined/joined.rs').read_text()
assert sites, 'no adapter calls identified'
for name in sorted(sites):
    assert f'pub fn {name}(' in abi, f'joined library lacks {name}'
    start = abi.index('{', abi.index(f'pub fn {name}(')) + 1
    end = abi.index('\n}', start)
    body = abi[start:end]
    assert body.count('Ok(out_ret)') == 1, name
    # Keep one early return per process. A destructor called during
    # unwinding must still be able to release its own loans normally.
    guard = f'''
    static SKIP: std::sync::OnceLock<std::sync::atomic::AtomicBool> = std::sync::OnceLock::new();
    if SKIP.get_or_init(|| std::sync::atomic::AtomicBool::new(
        std::env::var("GC_OMIT").as_deref() == Ok("{name}")))
        .swap(false, std::sync::atomic::Ordering::Relaxed) {{
        std::fs::write("omitted", "{name}").unwrap();
        return Err(LaserError::OverflowTrap);
    }}
'''
    hit = f'''static HIT: std::sync::Once = std::sync::Once::new();
    HIT.call_once(|| std::fs::write("{name}.hit", std::thread::current().name().unwrap_or("")).unwrap());
    Ok(out_ret)'''
    abi = abi[:start] + guard + body.replace('Ok(out_ret)', hit) + abi[end:]
Path('instrumented.rs').write_text(abi)
os.environ['GC_ABI'] = str(work / 'instrumented.rs')
for test in ('scratch', 'scratch_boundaries', 'staged', 'boundary', 'lending', 'roll_at', 'dense/twins'):
    shutil.copy(game/'core/tests'/f'{test}.rs', work)
with Path('scratch.rs').open('a') as f:
    f.write((world/'proof/seed.rs').read_text())
with Path('boundary.rs').open('a') as f:
    f.write((world/'construct/seed.rs').read_text())
    f.write((world/'capabilities/absent.rs').read_text())
shutil.copy(world/'difference/observe.rs', 'difference.rs')
shutil.copy(world/'missing/observe.rs', 'missing.rs')
shutil.copy(world/'missing/observed.txt', 'missing.txt')
shutil.copy(world/'emission/observe.rs', 'emission.rs')
shutil.copy(world/'emission/observed.txt', 'emissions.txt')
shutil.copy(world/'resource_text/observe.rs', 'resource_text.rs')
shutil.copy(world/'resource_text/observed.txt', 'reasons.txt')
shutil.copy(world/'diagnostics/recursive.rs', 'recursive.rs')
shutil.copy(world/'diagnostics/busy.txt', 'busy.txt')
shutil.copy(world/'pending_breaks/observe.rs', 'pending_breaks.rs')
shutil.copy(world/'pending_breaks/observed.txt', 'pending_breaks.txt')
shutil.copy(world/'ordinals/observe.rs', 'ordinals.rs')
shutil.copy(world/'ordinals/observed.txt', 'ordinals.txt')
shutil.copy(world/'propagation/observe.rs', 'propagation.rs')
shutil.copy(world/'staging_keys/observe.rs', 'staging_keys.rs')
shutil.copy(world/'staging_keys/observed.txt', 'staging_keys.txt')
shutil.copy(here/'bypass.rs', 'bypass.rs')
with (src/'world.rs').open('a') as f:
    f.write('\n' + (world/'break_pages/probe.rs').read_text())
shutil.copy(world/'break_pages/observe.rs', 'break_pages.rs')
shutil.copy(world/'break_pages/observed.txt', 'break_pages.txt')
with (src/'resources.rs').open('a') as f:
    f.write('\n' + (world/'cells/probe.rs').read_text())
    f.write('\n' + (world/'seals/probe.rs').read_text())
shutil.copy(world/'seals/observe.rs', 'seals.rs')
shutil.copy(world/'seals/observed.txt', 'seals.txt')
shutil.copy(world/'cells/observe.rs', 'cells.rs')
shutil.copy(world/'cells/observed.txt', 'cells.txt')
shutil.copy(world/'clone_failure/observe.rs', 'clone_failure.rs')
shutil.copy(world/'clone_failure/observed.txt', 'clone_failure.txt')
# Reach u64::MAX in the private control binary without simulating
# 2^64 ticks. Leave the stock Cargo suites and their inputs alone.
probe = (world/'epochs/observe.rs').read_text()
assert probe.count('scratch.epoch') == 3
with (src/'scratch.rs').open('a') as f:
    f.write('\n' + probe.replace('scratch.epoch', 'scratch.meta[0]'))
with (src/'lib.rs').open('a') as f:
    f.write('\npub use scratch::observe_epoch;\n')
shutil.copy(world/'epochs/observed.txt', 'epochs.txt')
required = {'exact_game_' + crate for crate in ('data', 'derive', 'math', 'store', 'durable')}
libs = {}
dirs = set()
with (out/'bypass-deps.jsonl').open() as stream:
    for line in stream:
        item = json.loads(line)
        if item.get('reason') != 'compiler-artifact':
            continue
        name = item['target']['name']
        for filename in item['filenames']:
            path = Path(filename)
            dirs.add(path.parent)
            if name in required and path.suffix in ('.rlib', '.so', '.dylib'):
                libs[name] = path
assert libs.keys() == required, libs.keys()
flags = ['rustc', '--edition', '2021', f'-L{out}']
flags.extend(f'--extern={name}={path}' for name, path in sorted(libs.items()))
flags.extend(f'-Ldependency={path}' for path in sorted(dirs))
library = work/'libexact_game_core.rlib'
subprocess.run([*flags, '--crate-name', 'exact_game_core', '--crate-type', 'rlib',
                str(src/'lib.rs'), '-o', str(library)], cwd=game, check=True)
subprocess.run([*flags, '--test', '--extern', f'exact_game_core={library}',
                str(work/'bypass.rs'), '-o', str(work/'run')], cwd=game, check=True)
os.environ.pop('GC_OMIT', None)

def invoke(label, *args):
    with Path(label+'.log').open('w') as stream:
        return subprocess.run(['./run', '--test-threads=1', *args], stdout=stream, stderr=subprocess.STDOUT).returncode

if invoke('control'):
    raise SystemExit(Path('control.log').read_text()[-1600:])
assert Path('factories.txt').read_bytes() == (world/'construct/factories.txt').read_bytes()
unseen = sorted(s for s in sites if not Path(s+'.hit').is_file())
assert not unseen, unseen
# Freeze control hits before a failing process overwrites another
# binding's marker. Exercise the dedicated queue observer on all
# four operations, including the empty drain during setup.
hits = {s: Path(s+'.hit').read_text() for s in sites}
refused = {}
for name in sorted(sites):
    test = 'break_publication' if name.startswith('gc_pending_break_') else hits[name]
    if name in ('gc_world_begin_pose', 'gc_world_finish_pose', 'gc_world_adopt_pose'):
        test = 'pose_revision'
    if name in ('gc_stage_admit', 'gc_stage_finish'):
        test = 'staging_keys'
    if name == 'gc_scratch_epoch':
        test = 'scratch_epochs'
    if name == 'gc_resource_write_claim':
        test = 'failed_clone'
    if name in ('gc_cell_set', 'gc_cell_swap', 'gc_cell_cache'):
        test = 'resource_cells'
    if name == 'gc_seal_claim':
        test = 'resource_seals'
    if name in ('gc_world_missing', 'gs_allocator_matches'):
        test = 'required_components'
    if name == 'gc_resource_unlisted':
        test = 'resource_refusals'
    if name == 'gc_pending_break_span':
        test = 'paged_breaks'
    assert test
    os.environ['GC_OMIT'] = name
    status = invoke(name, '--exact', test)
    assert Path('omitted').read_text() == name
    assert status != 0 and 'test result: FAILED' in Path(name+'.log').read_text(), (name, test, status)
    refused[name] = test
Path('refused.json').write_text(json.dumps(refused, sort_keys=True, indent=2)+'\n')
print(f'Refused {len(refused)} adapter bypasses')
