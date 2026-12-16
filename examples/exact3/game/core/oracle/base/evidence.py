"""Write a receipt only after every checked command has succeeded."""
import csv
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import subprocess
import sys

sys.dont_write_bytecode = True
from samples import samples
from receipts import collect

g = Path(__file__).resolve().parents[2]


def text(path):
    return Path(path).read_text().strip()


def read(path):
    return json.loads(text(path))


def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def rust(path):
    matches = re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored;', text(path))
    assert matches and sum(int(p) for p, _ in matches)
    return dict(passed=sum(int(p) for p, _ in matches),
                ignored=sum(int(i) for _, i in matches), failed=0)


def lean(path):
    data = read(path)
    assert data['ok'] and data['verification_mode'] == 'lean4' and data['lean_certify_ok']
    approved, total = data['lean_approved_sites'], data['lean_total_sites']
    assert 0 < approved <= total
    return dict(approved=approved, total=total, residual=total - approved)


def tests(path):
    matches = re.findall(r'3-arm parity test [^:]+: (\d+)/(\d+) passed', text(path))
    assert matches and all(a == b and int(a) > 0 for a, b in matches)
    return sum(int(a) for a, _ in matches)


def command(*args):
    return subprocess.check_output(args, text=True).strip()


shared = digest(g / 'types.lsrk')
assert shared in text(g / 'PLAN.md')
scope = ['game/core/' + p for p in ('src/chance.rs', 'src/save/lz.rs', 'src/world.rs',
                                    'tests/roll_at.rs')]
with Path('coverage.csv').open('w') as f:
    subprocess.run([sys.executable, g/'oracle/ledger.py', '--groups', '--receipts', 'receipts'], stdout=f, check=True)
with Path('coverage.csv').open() as f:
    rows = list(csv.DictReader(f))
assert len(rows) == len(set(r['rust_path'] for r in rows)) == 166
assert sum(int(r['rust_lines']) for r in rows) == 55081
for row in rows:
    for source in row['k_paths'].split():
        assert (g / source).is_file()
    if row['rust_path'] in scope:
        assert int(row['rung']) <= 3
pinned = g / 'oracle/base/samples.txt'
assert samples() == pinned.read_text(), 'Rust Garden or compact vectors changed'
generated = read('generated.json')
assert generated['valid_utf8'] + generated['invalid_utf8'] >= 1_000_000
assert generated['decoded'] + generated['invalid'] >= 1_000_000
assert generated['compressed'] + generated['raw'] >= 1_000_000
assert all(generated[name] > 0 for name in ('decoded', 'invalid', 'compressed', 'raw', 'valid_utf8', 'invalid_utf8'))
inputs = read('inputs.json')
replays = read('replays.json')
assert inputs['unique']['r'] == replays['roll']
assert inputs['unique']['c'] + inputs['unique']['d'] <= replays['block']
assert replays['addresses'] == len(text('reference.txt').splitlines())
assert digest('reference.txt') == digest('native.txt')
assert f"{replays['roll']} rolls and {replays['block']} blocks" in text('wasm.log')
assert f"{replays['addresses']} additional" in text('wasm.log')
mutants = int(re.fullmatch(r'rejected (\d+) mutations', text('mutations.log'))[1])
assert mutants > 0
graph_checks = re.search(r'(\d+)/(\d+) passed', text('record-graph/native.log'))
assert graph_checks and graph_checks[1] == graph_checks[2] and int(graph_checks[1]) > 0
graph_edits = re.fullmatch(r'Wasm matched (\d+) nested cue edits', text('record-graph/wasm.log'))
assert graph_edits and int(graph_edits[1]) > 0
bypasses = read('bypass/refused.json')
assert bypasses and all(v for v in bypasses.values())
assert {'gs_allocator_matches', 'gs_listed_slot'} <= bypasses.keys()
for method in ('new','create','append','take','read'):
    assert bypasses['owner_'+method] == 'paged_breaks'
for method in ('new','create','admit','finish'):
    assert bypasses['stage_owner_'+method] == 'staging_keys'
assert Path('stage-owner/stage_owner.lsrk').read_bytes().endswith((g/'world/stage_owner.lsrk').read_bytes())
assert digest('break-owner/break_owner.lsrk') == digest(g/'world/break_owner.lsrk')
for method in ('new','create','add','find'):
    assert bypasses['column_owner_'+method] == 'staging_keys'
assert digest('column-owner/column_owner.lsrk') == digest(g/'world/column_owner.lsrk')
for method in ('new','create','register','slot'):
    assert bypasses['list_owner_'+method] == 'resource_refusals'
assert bypasses['gs_listed_slot'] == 'resource_refusals'
for method in ('new','create','register','read','set','swap','cache'):
    assert bypasses['cell_owner_'+method] == 'resource_cells'
assert Path('cell-owner/cell_owner.lsrk').read_bytes().endswith((g/'world/cell_owner.lsrk').read_bytes())
for method in ('new','create','register','open','close'):
    assert bypasses['guard_owner_'+method] == 'resource_refusals'
assert bypasses['gc_resource_open'] and bypasses['gc_resource_close'] == 'resource_refusals'
assert Path('guard-owner/guard_owner.lsrk').read_bytes().endswith((g/'world/guard_owner.lsrk').read_bytes())
assert Path('list-owner/list_owner.lsrk').read_bytes().endswith((g/'world/list_owner.lsrk').read_bytes())
for method in ('new','create','take','give'):
    assert bypasses['scratch_owner_'+method] == 'nested_scratch'
for method in ('start','begin','snapshot'):
    assert bypasses['scratch_owner_'+method] == 'scratch_epochs'
assert Path('scratch-owner/scratch_owner.lsrk').read_bytes().endswith((g/'world/scratch_owner.lsrk').read_bytes())
core = rust('exact-game-core.log')
assert core == rust('harvest.log')
groups = collect(Path('receipts'), text('checks').splitlines(), text('compiler-pin'), text('exact3-pin'))
probes = {}
if 'delivery' in groups:
    results = text('delivery-audit/probe.log').splitlines()
    names = results.count('matched runtime name')
    pairs = results.count('matched message and cue')
    assert names > 0 and pairs > 0 and names + pairs == len(results)
    skipped = read('delivery-audit/skip.json')
    assert skipped and len(skipped) == len(set(skipped))
    probes['delivery'] = {
        'command': 'bash oracle/adapter/delivery.sh "$out"',
        'public_runtime_comparisons': names + 2*pairs,
        'skipped_bindings_refused': skipped,
        'bridge_sha256': digest(g/'delivery/oracle/adapter/names.rs'),
    }


def shared_checks():
    from test_report import verified
    reports = {}
    for driver in sorted((g/'shared').glob('*_test.lsrk')):
        name = driver.stem.removesuffix('_test')
        assert digest(driver) == digest(Path('shared')/driver.name)
        names = verified(driver.name, f'shared/{name}.tests.json')
        count = len(names)
        assert text(f'shared/{name}.run').splitlines()[0] == f'{name} Wasm passed {count} imported tests'
        targets = {}
        for target, suffix in [('native64', 'native'), ('wasm32', 'build')]:
            match = re.search(r'LEAN (\d+)/(\d+)', text(f'shared/{name}.{suffix}'))
            approved, total = map(int, match.groups())
            assert total >= approved
            targets[target] = dict(approved=approved, total=total, residual=total-approved)
        reports[name] = dict(three_arm=count, names=names, wasm=count, lean=targets,
                             sha256=digest(driver), wasm_sha256=digest(f'shared/{name}.wasm'))
    assert reports['look']['three_arm'] >= 5
    assert reports['deriverows']['three_arm'] == 34
    assert reports['deriveconstruct']['three_arm'] == 4
    shapes = Path('derive-rows/shapes.txt')
    assert digest(shapes) == digest(g.parent/'derive/oracle/core_shapes.txt')
    assert len(shapes.read_text().splitlines()) == 33
    reports['deriverows']['rust_shapes'] = 33
    reports['deriverows']['rust_shapes_sha256'] = digest(shapes)

    def verify_trace(name, tests_min, metric, expected, description, prefix=None, reference_name=None):
        assert reports[name]['three_arm'] >= tests_min
        if prefix is None:
            prefix = name + '-'
            reference, actual = prefix+'rust.txt', prefix+'k.txt'
        else:
            reference, actual = prefix+'reference.txt', prefix+'actual.txt'
        checked = digest(g/'oracle/base'/((reference_name or name)+'.txt'))
        assert checked == digest(reference) == digest(actual)
        refused = []
        for fault in ('skip', 'replace'):
            assert checked != digest(prefix+fault+'.txt')
            refused.append(fault)
        observed = len(text(reference).splitlines())
        assert observed == expected
        assert f'Wasm matched {observed} Rust {description}' in text(f'shared/{name}.run')
        reports[name][metric] = observed
        reports[name].update(trace_sha256=checked, refused=refused)

    verify_trace('payload', 5, 'bytes', 160, 'resource observations')
    verify_trace('declaration', 3, 'words', 144, 'declaration observations')
    verify_trace('calls', 3, 'words', 528, 'setup and tick observations')
    verify_trace('registration', 3, 'words', 128, 'registration observations')
    verify_trace('rebuild', 3, 'words', 72, 'rebuild observations')
    verify_trace('presentation', 3, 'words', 228, 'presentation observations')
    verify_trace('pending', 4, 'words', 72, 'pending observations')
    verify_trace('typed', 2, 'words', 144, 'typed observations')
    verify_trace('instance', 2, 'cases', 576, 'owner comparisons')
    verify_trace('capability', 2, 'words', 120, 'capability observations')
    verify_trace('capwire', 2, 'words', 300, 'capability wire observations')
    verify_trace('columnkind', 2, 'words', 240, 'column kind observations')
    assert digest(g/'oracle/base/columnkind-input.txt') == digest('columnkind-input.txt')
    verify_trace('parsed', 2, 'words', 312, 'parsed section observations')
    assert digest(g/'oracle/base/parsed-input.txt') == digest('parsed-input.txt')
    verify_trace('held', 4, 'words', 64, 'held observations')
    assert digest(g/'oracle/base/held-input.txt') == digest('held-input.txt')
    verify_trace('maker', 3, 'words', 62, 'maker observations')
    assert digest(g/'oracle/base/maker-input.txt') == digest('maker-input.txt')
    verify_trace('anchors', 4, 'words', 608, 'anchors observations')
    assert digest(g/'oracle/base/anchors-input.txt') == digest('anchors-input.txt')
    verify_trace('actions', 3, 'words', 180, 'actions observations')
    assert digest(g/'oracle/base/actions-input.txt') == digest('actions-input.txt')
    verify_trace('mail', 3, 'words', 102, 'mail observations')
    assert digest(g/'oracle/base/mail-input.txt') == digest('mail-input.txt')
    verify_trace('breaks', 4, 'words', 720, 'breaks observations')
    assert digest(g/'oracle/base/breaks-input.txt') == digest('breaks-input.txt')
    verify_trace('runindex', 5, 'words', 54, 'runindex observations')
    assert digest(g/'oracle/base/runindex-input.txt') == digest('runindex-input.txt')
    verify_trace('wake', 2, 'words', 121, 'wake observations')
    assert digest(g/'oracle/base/wake-input.txt') == digest('wake-input.txt')
    verify_trace('rigslot', 2, 'words', 198, 'rigslot observations')
    assert digest(g/'oracle/base/rigslot-input.txt') == digest('rigslot-input.txt')
    verify_trace('enginework', 2, 'words', 96, 'enginework observations')
    assert digest(g/'oracle/base/enginework-input.txt') == digest('enginework-input.txt')
    verify_trace('activity', 2, 'words', 240, 'activity observations')
    assert digest(g/'oracle/base/activity-input.txt') == digest('activity-input.txt')
    verify_trace('stepbind', 2, 'words', 575, 'stepbind observations')
    assert digest(g/'oracle/base/stepbind-input.txt') == digest('stepbind-input.txt')
    verify_trace('pubvalue', 3, 'words', 108, 'pubvalue observations')
    assert digest(g/'oracle/base/pubvalue-input.txt') == digest('pubvalue-input.txt')
    from spatial_provider import source as spatial_source
    assert Path('shared/spatial_ops.lsrk').read_text() == spatial_source(g)
    verify_trace('spatial', 3, 'words', 205, 'spatial observations')
    assert digest(g/'oracle/base/spatial-input.txt') == digest('spatial-input.txt')
    verify_trace('gamecatalog', 2, 'words', 429, 'gamecatalog observations')
    assert digest(g/'oracle/base/gamecatalog-input.txt') == digest('gamecatalog-input.txt')
    verify_trace('resbind', 3, 'words', 225, 'resbind observations')
    assert digest(g/'oracle/base/resbind-input.txt') == digest('resbind-input.txt')
    from resbind_provider import source as resbind_source
    assert Path('shared/resbind_ops.lsrk').read_text() == resbind_source(g)
    verify_trace('resourceedit', 3, 'words', 735, 'resourceedit observations')
    assert digest(g/'oracle/base/resourceedit-input.txt') == digest('resourceedit-input.txt')
    from resourceedit_provider import source as resourceedit_source
    assert Path('shared/resourceedit_ops.lsrk').read_text() == resourceedit_source(g)
    verify_trace('worldbatch', 3, 'words', 479, 'worldbatch observations')
    assert digest(g/'oracle/base/worldbatch-input.txt') == digest('worldbatch-input.txt')
    from worldbatch_provider import source as worldbatch_source, fixture as worldbatch_fixture
    assert Path('shared/worldbatch_inputs.lsrk').read_text() == worldbatch_fixture(g)
    assert Path('shared/worldbatch_ops.lsrk').read_text() == worldbatch_source(g)
    verify_trace('stagebatch', 2, 'words', 411, 'stagebatch observations')
    assert digest(g/'oracle/base/stagebatch-input.txt') == digest('stagebatch-input.txt')
    from stagebatch_provider import source as stagebatch_source
    assert Path('shared/stagebatch_ops.lsrk').read_text() == stagebatch_source(g)
    verify_trace('adopted', 2, 'words', 270, 'adopted observations')
    assert digest(g/'oracle/base/adopted-input.txt') == digest('adopted-input.txt')
    from adopted_provider import source as adopted_source
    assert Path('shared/adopted_ops.lsrk').read_text() == adopted_source(g)
    verify_trace('scratchrun', 3, 'words', 384, 'scratchrun observations')
    assert digest(g/'oracle/base/scratchrun-input.txt') == digest('scratchrun-input.txt')
    from scratchrun_provider import source as scratchrun_source
    assert Path('shared/scratchrun_ops.lsrk').read_text() == scratchrun_source(g)
    verify_trace('payloadread', 3, 'words', 1368, 'payloadread observations')
    assert digest(g/'oracle/base/payloadread-input.txt') == digest('payloadread-input.txt')
    verify_trace('lookdecode', 2, 'words', 70, 'lookdecode observations')
    assert digest(g/'oracle/base/lookdecode-input.txt') == digest('lookdecode-input.txt')
    verify_trace('scratchslot', 4, 'words', 144, 'scratchslot observations')
    assert digest(g/'oracle/base/scratchslot-input.txt') == digest('scratchslot-input.txt')
    from scratchslot_provider import source as scratchslot_source
    assert Path('shared/scratchslot_ops.lsrk').read_text() == scratchslot_source(g)
    verify_trace('gameterms', 4, 'words', 215, 'gameterms observations')
    assert digest(g/'oracle/base/gameterms-input.txt') == digest('gameterms-input.txt')
    verify_trace('scopeloans', 3, 'words', 312, 'scopeloans observations')
    assert digest(g/'oracle/base/scopeloans-input.txt') == digest('scopeloans-input.txt')
    verify_trace('depusers', 3, 'words', 264, 'depusers observations')
    assert digest(g/'oracle/base/depusers-input.txt') == digest('depusers-input.txt')
    verify_trace('sections', 3, 'words', 1153, 'sections observations')
    assert digest(g/'oracle/base/sections-input.txt') == digest('sections-input.txt')
    verify_trace('describe', 3, 'words', 1095, 'describe observations')
    assert digest(g/'oracle/base/describe-input.txt') == digest('describe-input.txt')
    from describe_provider import source as describe_source
    assert Path('shared/describe_ops.lsrk').read_text() == describe_source(g)
    verify_trace('scopetable', 4, 'words', 549, 'scopetable observations')
    assert digest(g/'oracle/base/scopetable-input.txt') == digest('scopetable-input.txt')
    verify_trace('ordkeys', 2, 'words', 715, 'ordkeys observations')
    assert digest(g/'oracle/base/ordkeys-input.txt') == digest('ordkeys-input.txt')
    verify_trace('tickets', 4, 'words', 1422, 'tickets observations')
    assert digest(g/'oracle/base/tickets-input.txt') == digest('tickets-input.txt')
    from tickets_provider import source as tickets_source
    assert Path('shared/tickets_ops.lsrk').read_text() == tickets_source(g)
    verify_trace('blockbind', 3, 'words', 120, 'blockbind observations')
    assert digest(g/'oracle/base/blockbind-input.txt') == digest('blockbind-input.txt')
    from blockbind_provider import source as blockbind_source
    assert Path('shared/blockbind_ops.lsrk').read_text() == blockbind_source(g)
    verify_trace('pubshape', 2, 'words', 65, 'pubshape observations')
    assert digest(g/'oracle/base/pubshape-input.txt') == digest('pubshape-input.txt')
    from pubshape_provider import source as pubshape_source
    assert Path('shared/pubshape_ops.lsrk').read_text() == pubshape_source(g)
    verify_trace('anchorkey', 2, 'words', 750, 'anchorkey observations')
    assert digest(g/'oracle/base/anchorkey-input.txt') == digest('anchorkey-input.txt')
    from anchorkey_provider import source as anchorkey_source
    assert Path('shared/anchorkey_ops.lsrk').read_text() == anchorkey_source(g)
    verify_trace('track', 3, 'words', 2409, 'track observations')
    assert digest(g/'oracle/base/track-input.txt') == digest('track-input.txt')
    from track_provider import source as track_source
    assert Path('shared/track_ops.lsrk').read_text() == track_source(g)
    verify_trace('identity', 1, 'words', 457, 'identity observations')
    assert digest(g/'oracle/base/identity-input.txt') == digest('identity-input.txt')
    from identity_provider import source as identity_source
    assert Path('shared/identity_ops.lsrk').read_text() == identity_source(g)
    verify_trace('listing', 2, 'words', 273, 'listing observations')
    assert digest(g/'oracle/base/listing-input.txt') == digest('listing-input.txt')
    from listing_provider import source as listing_source
    assert Path('shared/listing_ops.lsrk').read_text() == listing_source(g)
    verify_trace('rowread', 2, 'words', 1232, 'rowread observations')
    assert digest(g/'oracle/base/rowread-input.txt') == digest('rowread-input.txt')
    verify_trace('summary', 2, 'words', 90, 'summary observations')
    assert digest(g/'oracle/base/summary-input.txt') == digest('summary-input.txt')
    from summary_provider import source as summary_source
    assert Path('shared/summary_ops.lsrk').read_text() == summary_source(g)
    verify_trace('initialised', 2, 'words', 128, 'initialised observations')
    assert digest(g/'oracle/base/initialised-input.txt') == digest('initialised-input.txt')
    verify_trace('loadcontent', 1, 'words', 116, 'loadcontent observations')
    assert digest(g/'oracle/base/loadcontent-input.txt') == digest('loadcontent-input.txt')
    from loadcontent_provider import source as loadcontent_source
    assert Path('shared/loadcontent_ops.lsrk').read_text() == loadcontent_source(g)
    verify_trace('factory', 2, 'words', 84, 'factory observations')
    assert digest(g/'oracle/base/factory-input.txt') == digest('factory-input.txt')
    verify_trace('pieces', 3, 'words', 288, 'pieces observations')
    assert digest(g/'oracle/base/pieces-input.txt') == digest('pieces-input.txt')
    verify_trace('loanq', 2, 'words', 128, 'loanq observations')
    assert digest(g/'oracle/base/loanq-input.txt') == digest('loanq-input.txt')
    verify_trace('bake', 1, 'words', 25, 'bake observations')
    assert digest(g/'oracle/base/bake-input.txt') == digest('bake-input.txt')
    from bake_provider import source as bake_source
    assert Path('shared/bake_ops.lsrk').read_text() == bake_source(g)
    verify_trace('pagehash', 1, 'words', 59, 'pagehash observations')
    assert digest(g/'oracle/base/pagehash-input.txt') == digest('pagehash-input.txt')
    from pagehash_provider import source as pagehash_source
    assert Path('shared/pagehash_ops.lsrk').read_text() == pagehash_source(g)
    verify_trace('markcache', 1, 'words', 42, 'markcache observations')
    assert digest(g/'oracle/base/markcache-input.txt') == digest('markcache-input.txt')
    verify_trace('capture', 1, 'words', 292, 'capture observations')
    assert digest(g/'oracle/base/capture-input.txt') == digest('capture-input.txt')
    from capture_provider import source as capture_source
    assert Path('shared/capture_ops.lsrk').read_text() == capture_source(g)
    verify_trace('prepare', 2, 'words', 126, 'prepare observations')
    assert digest(g/'oracle/base/prepare-input.txt') == digest('prepare-input.txt')
    verify_trace('paths', 2, 'words', 378, 'paths observations')
    assert digest(g/'oracle/base/paths-input.txt') == digest('paths-input.txt')
    from paths_provider import source as paths_source
    assert Path('shared/plan_ops.lsrk').read_text() == paths_source(g)
    verify_trace('roots', 2, 'words', 88, 'roots observations')
    assert digest(g/'oracle/base/roots-input.txt') == digest('roots-input.txt')
    from roots_provider import source as roots_source
    assert Path('shared/root_ops.lsrk').read_text() == roots_source(g)
    verify_trace('overlayroot', 2, 'words', 112, 'overlayroot observations')
    assert digest(g/'oracle/base/overlayroot-input.txt') == digest('overlayroot-input.txt')
    from rigslot_provider import source as rigslot_source
    assert Path('shared/rig_ops.lsrk').read_text() == rigslot_source(g)
    from wake_provider import source as wake_source
    assert Path('shared/wake_ops.lsrk').read_text() == wake_source(g)
    from breaks_provider import source as breaks_source
    assert Path('shared/break_ops.lsrk').read_text() == breaks_source(g)
    from mail_provider import source as mail_source
    assert Path('shared/mail_ops.lsrk').read_text() == mail_source(g)
    from anchors_provider import source as anchors_source
    assert Path('shared/anchor_ops.lsrk').read_text() == anchors_source(g)
    from maker_provider import source as maker_source
    assert Path('shared/maker_ops.lsrk').read_text() == maker_source(g)
    verify_trace('recording', 4, 'words', 1572, 'recording observations')
    assert digest(g/'oracle/base/recording-input.txt') == digest('recording-input.txt')
    from recording_provider import source as recording_source
    assert Path('shared/read_ops.lsrk').read_text() == recording_source(g)
    verify_trace('resourceinfo', 2, 'words', 111, 'resourceinfo observations')
    assert digest(g/'oracle/base/resourceinfo-input.txt') == digest('resourceinfo-input.txt')
    verify_trace('loadhook', 3, 'words', 450, 'load hook observations')
    assert digest(g/'oracle/base/loadhook-input.txt') == digest('loadhook-input.txt')
    from loadhook_provider import source as loadhook_source
    assert Path('shared/load_routes.lsrk').read_text() == loadhook_source(g)
    verify_trace('resourcewire', 3, 'words', 441, 'resourcewire observations')
    assert digest(g/'oracle/base/resourcewire-input.txt') == digest('resourcewire-input.txt')
    verify_trace('seal', 3, 'words', 252, 'seal observations')
    assert digest(g/'oracle/base/seal-input.txt') == digest('seal-input.txt')
    from seal_provider import source as seal_source
    assert Path('shared/seal_hash.lsrk').read_text() == seal_source(g)
    verify_trace('projection', 6, 'words', 264, 'projection observations')
    assert digest(g/'oracle/base/projection-input.txt') == digest('projection-input.txt')
    from projection_provider import source as projection_source
    assert Path('shared/projection_ops.lsrk').read_text() == projection_source(g)
    from save_provider import source as save_source
    assert Path('shared/save_parser.lsrk').read_text() == save_source(g)
    verify_trace('lerp', 4, 'words', 360, 'track observations')
    for provider, minimum in [('kind', 4), ('banks', 4), ('versions', 3), ('detached', 4),
                              ('fetch', 3), ('effective', 2), ('meter', 3)]:
        assert reports[provider]['three_arm'] >= minimum
    for provider, minimum in [('shapes', 8), ('values', 7), ('diagnostics', 3),
                              ('fields', 4), ('sort', 4), ('migrate', 3)]:
        assert reports[provider]['three_arm'] >= minimum
    assert reports['loan']['three_arm'] >= 3
    assert reports['slot']['three_arm'] >= 4
    assert digest(g/'motion/sampling.lsrk') == digest('shared/sampling.lsrk')
    verify_trace('until', 2, 'words', 148, 'until observations')
    verify_trace('owner', 2, 'words', 256, 'render owner comparisons')
    verify_trace('simread', 5, 'words', 64, 'simulation observations')
    verify_trace('camera', 4, 'words', 96, 'camera observations')
    verify_trace('boundary', 3, 'words', 112, 'boundary observations')
    verify_trace('proof', 5, 'words', 120, 'proof observations')
    verify_trace('change', 4, 'words', 54, 'look change observations')
    assert 'test_gc_render_retry' in reports['render']['names']
    verify_trace('arguments', 4, 'words', 192, 'argument observations')
    verify_trace('equality', 3, 'cases', 378, 'comparison and retry cases', 'compare/', 'compare')
    verify_trace('boxes', 4, 'cases', 29, 'clone and cleanup histories', 'compare/box-')
    wire = reports['argwire']
    assert wire['three_arm'] >= 2
    pattern = r'accepted (\d+) ended (\d+) invalid (\d+)'
    native = re.fullmatch('Native '+pattern, text('wire-native.log'))
    wasm = re.fullmatch('Wasm '+pattern, text('wire-wasm.log'))
    assert native and wasm and native.groups() == wasm.groups()
    counts = list(map(int, native.groups()))
    assert sum(counts) == 1_000_008 and min(counts) > 0
    for control in ('skip', 'replace'):
        assert text('wire-'+control+'.log').startswith('Mismatch at ')
    wire.update(generated=sum(counts), seed='0x46edc70abe60752f',
                accepted=counts[0], end=counts[1], invalid=counts[2],
                refused=['skip', 'replace'])
    manifest = text(g/'shared/join').splitlines()
    for name in manifest:
        assert digest(g/'shared'/name) == digest(Path('shared')/name)
    return dict(command='bash shared/check.sh "$out"', tests=reports,
                sources={name: digest(g/'shared'/name) for name in manifest})


def data_checks():
    from test_report import verified
    names = verified('data.lsrk', 'data/tests.json')
    counts = read('data/shared/replay.json')
    assert counts == dict(gdsequal=576, schema=264, evolution=512, convert=72, pathname=12,
                          slot=17, gdsvalue=565, gdsfragment=10, gdsdecode=20,
                          gdssort=216, gdsfields=27, sort=28)
    assert sum(n.startswith('test_gds_bad_') for n in names) == 22
    assert len(names) == 48 and text('data/wasm.log') == f'wasm32 {len(names)} passed'
    return dict(vectors=counts, three_arm=len(names), wasm=len(names), altered=22,
                source_sha256=digest('data/data.lsrk'), wasm_sha256=digest('data/data.wasm'))


laser_hash, checker_hash = Path('compiler-pair').read_text().splitlines()
assert all(re.fullmatch('[0-9a-f]{64}', value) for value in (laser_hash, checker_hash))
receipt = {
    'compiler_sha256': laser_hash, 'lean_checker_sha256': checker_hash,
    'crate': 'exact-game-core',
    'group': 'base',
    'shared_providers': shared_checks(),
    'data_providers': data_checks(),
    'resource_cells': {
        'owner_sha256': digest('cell-owner/cell_owner.lsrk'),
        'binding_sha256': digest('cell-owner/abi/cell_owner.rs'),
        'archive_sha256': digest('libcells.a'),
    },
    'resource_guards': {
        'owner_sha256': digest('guard-owner/guard_owner.lsrk'),
        'binding_sha256': digest('guard-owner/abi/guard_owner.rs'),
        'archive_sha256': digest('libguards.a'),
    },
    'resource_lists': {
        'owner_sha256': digest('list-owner/list_owner.lsrk'),
        'binding_sha256': digest('list-owner/abi/list_owner.rs'),
        'archive_sha256': digest('liblists.a'),
    },
    'scratch_loans': {
        'owner_sha256': digest('scratch-owner/scratch_owner.lsrk'),
        'binding_sha256': digest('scratch-owner/abi/scratch_owner.rs'),
        'archive_sha256': digest('libscratch.a'),
    },
    'stage_directory': {
        'owner_sha256': digest('column-owner/column_owner.lsrk'),
        'binding_sha256': digest('column-owner/abi/column_owner.rs'),
        'archive_sha256': digest('libcolumns.a'),
    },
    'stage_keys': {
        'owner_sha256': digest('stage-owner/stage_owner.lsrk'),
        'binding_sha256': digest('stage-owner/abi/stage_owner.rs'),
        'archive_sha256': digest('libstage.a'),
    },
    'break_page': {
        'owner_sha256': digest('break-owner/break_owner.lsrk'),
        'source_fields_sha256': digest('break-owner/fields.lsrk'),
        'binding_sha256': digest('break-owner/abi/break_owner.rs'),
        'archive_sha256': digest('libbreaks.a'),
    },
    'joined': {
        'sources': read('sources.json'),
        'source_sha256': digest('joined.lsrk'),
        'native64': lean('joined-native64.json'),
        'wasm32': lean('joined-wasm32.json'),
        'commands': ['./check.sh build', 'bash check.sh (from each listed group)'],
        'group_checks_passed': text('checks').splitlines(),
        'group_receipts': groups,
        'record_graph': {'tests': int(graph_checks[1]), 'wasm_edits': int(graph_edits[1])},
        'native_imports': read('imports.json'), 'runtime_probes': probes,
    },
    'exact3_pin': text('exact3-pin'),
    'compiler_pin': text('compiler-pin'),
    'host': {'system': platform.system(), 'release': platform.release(),
             'machine': platform.machine(), 'rust': subprocess.check_output(['rustc', '--version'], text=True, cwd=Path(os.environ['RUST_TREE']) / 'game').strip(),
             'clang': command('clang', '--version').splitlines()[0],
             'node': command('node', '--version'), 'bun': command('bun', '--version')},
    'entry': './check.sh',
    'shared_sha256': shared,
    'library_join_sha256': digest('gc.lsrk'),
    'rungs': {
        '1': {
            'commands': [
                'laser verify gc.lsrk --lean --target={native64,wasm32} --json (one per target)',
                'laser verify tests.lsrk --lean --target=native64 --json',
                'laser build gc.lsrk --lean --release --target=native64 --emit-abi abi --static-lib libgc.a',
                'laser build gc.lsrk --lean --release --target=wasm32 -o gc.wasm',
            ],
            'native64': lean('native64.json'), 'wasm32': lean('wasm32.json'),
            'native_tests': lean('tests.json'), 'builds': 2,
        },
        '2': {
            'commands': [
                'bash oracle/base/harvest.sh $out',
                'bash oracle/base/record.sh $out',
                'python3 oracle/base/replay.py (laser test per vector batch, native)',
                'python3 oracle/base/small.py',
                'laser test tests.lsrk --target=native64',
                'python3 oracle/base/sweep.py',
                './oracle > native.txt && cmp reference.txt native.txt',
                'bash oracle/base/generated.sh $out',
                'node oracle/base/wasm.mjs',
            ],
            'harvest_tests': rust('harvest.log'), 'inputs': inputs,
            'arms': ['native-O3', 'ASan/UBSan with forced checks', 'Pilot'],
            'replay_tests': tests('replay.log'), 'additional_tests': tests('tests.log'),
            'vectors': replays, 'vectors_per_arm': sum(replays.values()),
            'generated_native_blocks': generated,
            'wasm_vectors': sum(replays.values()), 'native_extra_utf8_admissions': 2 * 65536,
            'mutations_rejected': mutants, 'mutations_survived': 0,
            'retained_samples_sha256': digest(pinned),
            'rust_answers_sha256': digest('vectors.bin'),
            'rust_addresses_sha256': digest('reference.txt'),
        },
        '3': {
            'commands': ['bash oracle/adapter/test.sh $out',
                         'cargo test --offline --locked -p exact-game-core',
                         'cargo test --offline --locked -p exact-game-drift'],
            'adapter_bypasses_refused': bypasses,
            'core': core, 'dependent': 'exact-game-drift', 'dependent_tests': rust('exact-game-drift.log'),
            'files': scope, 'partial': {'game/core/src/world.rs': 'roll, roll_n, roll_at, roll_n_at only'},
        },
    },
}
(g / 'evidence.json').write_text(json.dumps(receipt, indent=2, sort_keys=True) + '\n')
print('Recorded', sum(replays.values()), 'vectors per arm and', mutants, 'rejected mutations')
