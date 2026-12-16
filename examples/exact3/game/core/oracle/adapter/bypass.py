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


def omit(name, error):
    # Keep one early return per process. A destructor called during
    # unwinding must still be able to release its own loans normally.
    return f'''
    static SKIP: std::sync::OnceLock<std::sync::atomic::AtomicBool> = std::sync::OnceLock::new();
    if SKIP.get_or_init(|| std::sync::atomic::AtomicBool::new(
        std::env::var("GC_OMIT").as_deref() == Ok("{name}")))
        .swap(false, std::sync::atomic::Ordering::Relaxed) {{
        std::fs::write("omitted", "{name}").unwrap();
        return Err({error});
    }}
'''


# Persistent owners have separate ABIs. Cover every explicit method
# and both construction calls before they run.
lib = src/'lib.rs'
owner_sites = {}
bindings = {}
for kind, label, test, expected in [
        ('break','owner','paged_breaks',{'append','take','read'}),
        ('stage','stage_owner','staging_keys',{'admit','finish'}),
        ('cell','cell_owner','resource_cells',{'register','read','swap','cache','set'}),
        ('guard','guard_owner','resource_refusals',{'register','open','close'}),
        ('list','list_owner','resource_refusals',{'register','slot'}),
        ('column','column_owner','staging_keys',{'add','find'}),
        ('scratch','scratch_owner','nested_scratch',{'start','begin','take','give','snapshot'})]:
    binding = out/(kind+'-owner')/'abi'/(kind+'_owner.rs')
    owner = binding.read_text()
    methods = set(re.findall(r'pub fn r#(\w+)\(', owner)) | {'new','create'}
    assert methods == expected | {'new','create'}
    for method in sorted(methods):
        name = label + '_' + method
        owner_sites[name] = test
        if kind == 'scratch' and method in ('start','begin','snapshot'):
            owner_sites[name] = 'scratch_epochs'
        prefix = '' if method in ('new','create') else 'r#'
        start = owner.index('{', owner.index(f'pub fn {prefix}{method}(')) + 1
        marker = f'''
            static HIT: std::sync::Once = std::sync::Once::new();
            HIT.call_once(|| std::fs::write("{name}.hit", std::thread::current().name().unwrap_or("")).unwrap());
        '''
        owner = owner[:start] + omit(name, 'Error::Trap') + marker + owner[start:]
    instrumented = work/(kind+'_owner.rs')
    instrumented.write_text(owner)
    bindings[instrumented] = binding
    assert lib.read_text().count(str(binding)) == 1
    lib.write_text(lib.read_text().replace(str(binding), str(instrumented)))

for name in sorted(sites):
    assert f'pub fn {name}(' in abi, f'joined library lacks {name}'
    start = abi.index('{', abi.index(f'pub fn {name}(')) + 1
    end = abi.index('\n}', start)
    body = abi[start:end]
    assert body.count('Ok(out_ret)') == 1, name
    guard = omit(name, 'LaserError::OverflowTrap')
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
scratch_file = src/'scratch.rs'
scratch_body = scratch_file.read_text()
packed_scratch = scratch_body
for stem in ('scratch','proof'):
    current = (here/(stem+'.rs')).read_text().rstrip()
    assert packed_scratch.count(current) == 1
    packed_scratch = packed_scratch.replace(current, (here/(stem+'_packed.rs')).read_text().rstrip())
packed_scratch += '\n' + probe.replace('scratch.epoch', 'scratch.meta[0]')
active_probe = probe.replace('let mut scratch = Scratches::default();', 'let mut scratch = Scratches::new(start);')
active_probe = active_probe.replace('scratch.epoch = start;', 'let mut words = Vec::new();')
active_probe = active_probe.replace('scratch.epoch;', '{ scratch.project(&mut words); words[0] };')
scratch_file.write_text(scratch_body+'\n'+active_probe)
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


def compile_control(target):
    library = work/f'lib{target}.rlib'
    subprocess.run([*flags, '--crate-name', 'exact_game_core', '--crate-type', 'rlib',
                    str(src/'lib.rs'), '-o', str(library)], cwd=game, check=True)
    subprocess.run([*flags, '--test', '--extern', f'exact_game_core={library}',
                    str(work/'bypass.rs'), '-o', str(work/target)], cwd=game, check=True)


compile_control('run')
os.environ.pop('GC_OMIT', None)


def invoke(label, *args, target='run'):
    with Path(label+'.log').open('w') as stream:
        return subprocess.run(['./'+target, '--test-threads=1', *args], stdout=stream, stderr=subprocess.STDOUT).returncode

if invoke('control'):
    raise SystemExit(Path('control.log').read_text()[-1600:])
assert Path('factories.txt').read_bytes() == (world/'construct/factories.txt').read_bytes()
# The constructor observer appends on each invocation. A skipped
# binding can emit a partial trace before the expected failure.
# Keep the successful run independent of every injected fault.
Path('factories.txt').rename('control-factories.txt')
# Preserve the packed ABI checks in a second executable using the
# earlier adapters. The ordinary suites use live owners.
packed = set(re.findall(r'gc::(gc_pending_break_\w+)', (here/'packed.rs').read_text()))
packed.remove('gc_pending_break_span')
assert packed == {'gc_pending_break_'+s for s in ('words','push','take','entity')}
assert packed <= sites
stage = set(re.findall(r'gc::(gc_stage_\w+)', (here/'staging_packed.rs').read_text()))
assert stage == {'gc_stage_admit','gc_stage_finish'} and stage <= sites
packed.update(stage)
assert 'gc_staging_column' in sites
packed.add('gc_staging_column')
packed.add('gs_listed_slot')
packed.add('gc_resource_close')
packed.update(('gc_cell_set','gc_cell_swap','gc_cell_cache'))
scratch = {'gc_scratch_init','gc_scratch_epoch','gc_world_with_scratch','gc_scratch_return'}
assert scratch <= sites
packed.update(scratch)


def recorded(names):
    unseen = sorted(s for s in names if not Path(s+'.hit').is_file())
    assert not unseen, unseen
    return {s: Path(s+'.hit').read_text() for s in names}


# Freeze each control's own observations before the next executable.
hits = recorded((sites - packed) | owner_sites.keys())
world_file = src/'world.rs'
code = world_file.read_text()
active = (here/'breaks.rs').read_text()
assert code.count(active) == 1
world_file.write_text(code.replace(active, (here/'packed.rs').read_text()))
stage_file = src/'staged.rs'
stage_code = stage_file.read_text()
stage_file.write_text((out/'packed_staged.rs').read_text())
scratch_file.write_text(packed_scratch)
resource_file = src/'resources.rs'
resource_code = resource_file.read_text()
resource_file.write_text((out/'packed_resources.rs').read_text() + '\n'
                         + (world/'cells/probe.rs').read_text() + '\n'
                         + (world/'seals/probe.rs').read_text())
try:
    compile_control('packed')
finally:
    world_file.write_text(code)
    stage_file.write_text(stage_code)
    resource_file.write_text(resource_code)
    scratch_file.write_text(scratch_body+'\n'+active_probe)
    for instrumented, binding in bindings.items():
        lib.write_text(lib.read_text().replace(str(instrumented), str(binding)))
for test in ('break_publication','paged_breaks','staging_keys','scratch_epochs','nested_scratch','resource_refusals','resource_cells',
             'staged::a_commit_spawns_the_whole_batch_and_a_dropped_staging_nothing'):
    assert not invoke('packed_'+test, '--exact', test, target='packed')
sites.update(owner_sites)
hits.update(recorded(packed))
assert set(hits) == sites
refused = {}
for name in sorted(sites):
    test = 'break_publication' if name.startswith('gc_pending_break_') else hits[name]
    if name in ('gc_world_begin_pose', 'gc_world_finish_pose', 'gc_world_adopt_pose'):
        test = 'pose_revision'
    if name in ('gc_stage_admit', 'gc_stage_finish'):
        test = 'staging_keys'
    if name == 'gc_staging_column':
        test = 'staged::a_commit_spawns_the_whole_batch_and_a_dropped_staging_nothing'
    if name == 'gc_scratch_epoch':
        test = 'scratch_epochs'
    if name == 'gc_resource_write_claim':
        test = 'failed_clone'
    if name in ('gc_cell_set', 'gc_cell_swap', 'gc_cell_cache'):
        test = 'resource_cells'
    if name == 'gc_seal_claim':
        test = 'resource_seals'
    if name in ('gs_listed_slot','gc_resource_close'):
        test = 'resource_refusals'
    if name in ('gc_world_missing', 'gs_allocator_matches'):
        test = 'required_components'
    if name == 'gc_resource_unlisted':
        test = 'resource_refusals'
    if name == 'gc_pending_break_span':
        test = 'paged_breaks'
    assert test
    os.environ['GC_OMIT'] = name
    if name in owner_sites:
        test = owner_sites[name]
    status = invoke(name, '--exact', test, target='packed' if name in packed else 'run')
    assert Path('omitted').read_text() == name
    assert status != 0 and 'test result: FAILED' in Path(name+'.log').read_text(), (name, test, status)
    refused[name] = test
Path('refused.json').write_text(json.dumps(refused, sort_keys=True, indent=2)+'\n')
print(f'Refused {len(refused)} adapter bypasses')
