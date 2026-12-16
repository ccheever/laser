"""Publish the scope of a completed World run alongside its receipt."""
from pathlib import Path
import csv
import json

root = Path(__file__).resolve().parents[1]
proof = json.loads((root/'evidence.json').read_text())['rungs']
with (root/'coverage.csv').open() as stream:
    rows = list(csv.DictReader(stream))
assert len(rows) == 14 and {r['rust_path'] for r in rows} == set(proof['2']['files'])
replays = proof['3']['public_replays']
assert replays['resources'] == 6 and replays['capabilities'] == 4
changes = {
    'src/world.rs': ('capabilities.lsrk liveness.lsrk',
        'Four roll methods, clock, hook dispatch and ordered capability searches use K at runtime. Empty and Transform bundles, leaf removal, breaks and Value lending have narrower replays. Rust keeps generic storage and callbacks.'),
    'src/resources.rs': ('access.lsrk hash_plan.lsrk directory.lsrk restore.lsrk writes.lsrk',
        'K owns listed lookup, bindings, guard admission, write stamps, digest dispatch, capture seals and restore decisions. Rust retains typed cells, encoding, page callbacks and allocation.'),
    'src/staged.rs': ('columns.lsrk',
        'K selects registered columns in the running adapter. Transform transactions cover reservation, validation, abort and ordered commit. Rust still decodes arbitrary saved rows.'),
    'src/scratch.rs': ('proof.lsrk',
        'Runtime slot metadata, epochs, loans, retry, proof scheduling and comparison. Rust executes callbacks, history operations and hashing.'),
    'tests/staged.rs': ('oracle/columns/replay.lsrk',
        'Four transactions including the panic plus real column selections. Sim hash comparisons remain in Rust.'),
    'tests/boundary.rs': ('oracle/capabilities/replay.lsrk',
        'The three hook tests run with K scheduling and ordered capability search. Rust owns typed effects and panic unwind.'),
    'tests/miri.rs': ('owned.lsrk oracle/owned/replay.lsrk oracle/maps/replay.lsrk',
        'Anchor conflicts, owning row copies and releases, small PagedMap splits and fork retirement. Checkpoint paths remain in Rust. Ordinary rustc only.'),
    'tests/cow_paging_020.rs': ('liveness.lsrk oracle/entities/replay.lsrk oracle/ergonomics/wide.lsrk oracle/ergonomics/callbacks.lsrk',
        'Hot copy attribution, reset and restoration. Map forks, updates, retain, poison, set membership and EntityMap generation pruning. The full copy audit and Sim hash remain in Rust.'),
}
if 'fixed_rows' in proof['2']:
    paths, notes = changes['src/staged.rs']
    changes['src/staged.rs'] = (paths + ' fixed_rows.lsrk',
        notes.replace('Transform transactions', 'Transform, bool, u32 and u64 transactions'))
if 'text_rows' in proof['2']:
    paths, notes = changes['src/staged.rs']
    changes['src/staged.rs'] = (paths + ' text_rows.lsrk',
        notes.replace('u32 and u64 transactions', 'u32, u64 and String transactions'))
if 'construction' in proof['2'] and {'gc_world_construct', 'gc_world_constructed'} <= proof['3'].get('adapter_bypasses_refused', {}).keys():
    paths, notes = changes['src/world.rs']
    changes['src/world.rs'] = (paths + ' construct.lsrk',
        notes.replace('Four roll methods', 'Construction order and keys, four roll methods'))
if 'gc_scratch_probe' in proof['3'].get('adapter_bypasses_refused', {}):
    paths, notes = changes['src/scratch.rs']
    changes['src/scratch.rs'] = (paths + ' scratch_search.lsrk',
        notes.replace('Runtime slot metadata', 'Ordered type search, runtime slot metadata'))
if 'scratch_diagnostics' in proof['2']:
    paths, notes = changes['src/scratch.rs']
    changes['src/scratch.rs'] = (paths + ' scratch_text.lsrk vendor/game/data/escape.lsrk',
        notes.replace('scheduling and comparison', 'scheduling, comparison and mismatch formatting'))
if 'gc_scratch_busy' in proof['3'].get('adapter_bypasses_refused', {}):
    paths, notes = changes['src/scratch.rs']
    changes['src/scratch.rs'] = (paths, notes.replace('mismatch formatting', 'mismatch and nested loan formatting'))
if proof['2'].get('transform_operations') == 360:
    paths, notes = changes['src/world.rs']
    changes['src/world.rs'] = (paths + ' transform.lsrk',
        notes.replace('Transform bundles', 'Transform bundles, reads, replacements, removals and queries'))
if proof['2'].get('guarded_transforms') == 293:
    paths, notes = changes['src/world.rs']
    changes['src/world.rs'] = (paths + ' transform_guard.lsrk guards.lsrk holds.lsrk',
        notes.replace('reads, replacements', 'reads, write guards, first-write marks, replacements'))
if 'emission_requests' in proof['2']:
    paths, notes = changes['src/world.rs']
    changes['src/world.rs'] = (paths + ' emission.lsrk',
        notes.replace('hook dispatch', 'message, cue and break admission, hook dispatch'))
if proof['2'].get('fallback_rows') == 16380:
    changes['tests/dense.rs'] = ('oracle/fallback/replay.lsrk oracle/fallback/cost.lsrk',
        'Summing order and first divergence, four ticks of WorldPose reads and three copy and propagation cost cases. Readers, watch, checkpoint and poison remain Rust.')
if 'dense_interrupt' in proof['2']:
    paths, notes = changes['tests/dense.rs']
    changes['tests/dense.rs'] = (paths + ' oracle/interrupt/replay.lsrk',
        notes.replace('Readers, watch, checkpoint and poison remain Rust.',
                      'Count watches, refusal after panic and opening the prior checkpoint. Readers and repeated save and restore remain Rust.'))
    changes['tests/dense/twins.rs'] = ('oracle/interrupt/replay.lsrk',
        'Dense setup, ticks, replaced slots, uncached hash fold and panic after a write. Rust owns ordinary traversal, present and unwinding.')
if proof['2'].get('dense_interrupt', {}).get('panic_bytes') == 180:
    paths, notes = changes['tests/dense.rs']
    changes['tests/dense.rs'] = (paths + ' dense/digest.lsrk',
        notes.replace('refusal after panic', 'full refusal after tick unwind'))
if 'dense_readers' in proof['2']:
    paths, notes = changes['tests/dense.rs']
    changes['tests/dense.rs'] = (paths + ' dense/readers.lsrk oracle/readers/replay.lsrk',
        notes.replace('Readers and repeated save and restore remain Rust.',
                      'Changed sets, page ranges and presentation counters. Repeated save and restore remain Rust.'))
    paths, notes = changes['tests/dense/twins.rs']
    changes['tests/dense/twins.rs'] = (paths + ' dense/readers.lsrk',
        notes.replace('Rust owns ordinary traversal, present and unwinding.',
                      'K projects change sets and Shown counters. Rust owns ordinary traversal, rendering and unwinding.'))
if 'dense_checkpoints' in proof['2']:
    paths, notes = changes['tests/dense.rs']
    changes['tests/dense.rs'] = (paths + ' dense/checkpoints.lsrk oracle/checkpoints/replay.lsrk',
        notes.replace('Repeated save and restore remain Rust.',
                      'Retained checkpoints, restore and repeated hashes. Save round trips remain Rust.'))
if 'dense_saves' in proof['2']:
    paths, notes = changes['tests/dense.rs']
    changes['tests/dense.rs'] = (paths + ' oracle/checkpoints/wire.lsrk',
        notes.replace('Save round trips remain Rust.', 'K writes both save formats. Rust loads them.'))
if 'dense_reloads' in proof['2']:
    paths, notes = changes['tests/dense.rs']
    changes['tests/dense.rs'] = (paths + ' oracle/checkpoints/load.lsrk vendor/game/store/base/page/table.lsrk vendor/game/store/base/page/decode.lsrk',
        notes.replace('Rust loads them.', 'K reloads the captured columns and resumes the hashes. Rust owns generic game loading.'))
if 'permuted' in proof['2']:
    paths, notes = changes['tests/dense.rs']
    changes['tests/dense.rs'] = (paths + ' dense/ordinary.lsrk oracle/ordinary/replay.lsrk oracle/permuted/replay.lsrk',
        notes.replace('Summing order and first divergence', 'Summing divergence, Twins in both orders at five seeds'))
if 'ordinary' in proof['2']:
    paths, notes = changes['tests/dense/twins.rs']
    changes['tests/dense/twins.rs'] = (paths + ' dense/ordinary.lsrk oracle/ordinary/replay.lsrk',
        'Both traversals, setup, slot reuse, watches, poison, six digests and 9,092 current and previous Shown rows per form. Rust owns unwinding and generic presentation.')
if proof['2'].get('drift_bodies') == 1800:
    paths, notes = changes['tests/miri.rs']
    changes['tests/miri.rs'] = (paths + ' body_pages.lsrk oracle/drift/move.lsrk oracle/drift/replay.lsrk',
        notes.replace('Checkpoint paths remain in Rust.', 'K replays 12 checkpoint and fork snapshots of Body. Sim hashes and save codecs remain in Rust.'))
if proof['2'].get('drift_seeded') == 150:
    paths, notes = changes['tests/miri.rs']
    changes['tests/miri.rs'] = (paths, notes.replace('K replays 12', 'K initializes positions, velocities and phases from the seed and replays 12'))
if 'anchor_hashes' in proof['2']:
    paths, notes = changes['tests/miri.rs']
    changes['tests/miri.rs'] = (paths + ' oracle/anchors/replay.lsrk oracle/stage_frames/digest.lsrk',
        notes.replace('Sim hashes and save codecs remain in Rust.', 'K compares Anchor hashes after writes, reuse and restore. Drift hashes and save codecs remain in Rust.'))
if 'drift_checkpoint' in proof['2']:
    paths, notes = changes['tests/miri.rs']
    changes['tests/miri.rs'] = (paths + ' oracle/drift/digest.lsrk oracle/drift/frame.lsrk',
        notes.replace('Drift hashes and save codecs remain in Rust.', 'K compares the twelve Drift hash pairs and writes the uncompressed checkpoint. The wide load still copies rows directly.'))
if proof['2'].get('drift_checkpoint', {}).get('restored_ticks') == [2,3]:
    paths, notes = changes['tests/miri.rs']
    changes['tests/miri.rs'] = (paths + ' oracle/drift/wide.lsrk',
        notes.replace('writes the uncompressed checkpoint. The wide load still copies rows directly.', 'writes both forms, loads its compact frame into a wider page and checks the next tick. Rust still presents.'))
if 'drift_derived' in proof['2']:
    paths, notes = changes['tests/miri.rs']
    changes['tests/miri.rs'] = (paths + ' oracle/drift/reach.lsrk oracle/drift/published.lsrk ../looks/transaction.lsrk',
        notes.replace('Rust still presents.', 'K compares Reach, the empty Narrow report and all 150 spawn breaks. Rust still reports borrow panics.'))
if 'page_refusals' in proof['2']:
    paths, notes = changes['tests/miri.rs']
    changes['tests/miri.rs'] = (paths + ' page_reason.lsrk oracle/page_reason/replay.lsrk',
        notes.replace('Rust still reports borrow panics.', 'K compares both page refusals. Rust unwinds.'))
if 'map_snapshots' not in proof['2']:
    changes['tests/cow_paging_020.rs'] = ('liveness.lsrk oracle/entities/replay.lsrk',
        'Hot copy attribution, reset and restoration. EntityMap round trip and generation pruning. The full copy audit and Sim hash remain in Rust.')
if 'large_snapshots' in proof['2'].get('copy', {}):
    paths, notes = changes['tests/cow_paging_020.rs']
    changes['tests/cow_paging_020.rs'] = (paths + ' ../views/audit.lsrk',
        notes.replace('The full copy audit and Sim hash remain in Rust.', 'Views checks all four columns. The Sim hash remains in Rust.'))
if 'notes_frame' in proof['2']:
    paths, notes = changes['tests/cow_paging_020.rs']
    changes['tests/cow_paging_020.rs'] = (paths + ' oracle/notes/frame.lsrk oracle/notes/digest.lsrk oracle/notes/replay.lsrk',
        notes.replace('The Sim hash remains in Rust.', 'K saves and reloads the Notes map and checks both simulation hashes.'))
if replays.get('differences') == 1:
    paths, notes = changes['src/resources.rs']
    changes['src/resources.rs'] = (paths + ' difference.lsrk', notes + ' K compares retained identities and emits presence labels.')
for name in ('scratch', 'scratch_boundaries'):
    changes[f'tests/{name}.rs'] = ('oracle/proof/replay.lsrk',
        'Epochs, callback loans, unwind retry and proof history operations. Rust runs the histories and typed game. The upstream scratch ignore remains.')
if 'computed_scratch_hashes' in proof['2']:
    changes['tests/scratch.rs'] = ('oracle/proof/replay.lsrk oracle/proof/games.lsrk dense/digest.lsrk',
        'K executes Example and Delay proof steps, recomputes all three hashes and checks keys. Rust supplies generic Sim operations. The exact attribution ignore remains.')
if 'scratch_restore' in proof['2']:
    paths, notes = changes['tests/scratch.rs']
    changes['tests/scratch.rs'] = (paths + ' oracle/scratch_restore/replay.lsrk',
        notes.replace('Rust supplies', 'K writes and loads Example and rewinds its checkpoint. Rust supplies'))
if 'scratch_attribution' in proof['2']:
    paths, notes = changes['tests/scratch.rs']
    changes['tests/scratch.rs'] = (paths + ' oracle/attribution/replay.lsrk scratch_text.lsrk',
        notes.replace('The exact attribution ignore remains.',
                      'The isolated ignored assertion fails upstream. K reproduces both actual type names and the message.'))
if 'stage_frames' in proof['2']:
    changes['tests/staged.rs'] = ('oracle/columns/replay.lsrk oracle/stage_frames/replay.lsrk oracle/stage_frames/digest.lsrk oracle/stage_frames/frame.lsrk',
        'Four original cases including the panic. K compares all six hashes and both saves after real staging, cancellation and independent spawns.')
if 'scratch_edges' in proof['2']:
    changes['tests/scratch_boundaries.rs'] = ('oracle/scratch_edges/replay.lsrk oracle/scratch_edges/frame.lsrk oracle/scratch_restore/schema.lsrk',
        'K executes the two edit and rebuild rounds, load, restore, clear retries and poison transitions. The Rust host unwinds and invokes arbitrary typed callbacks.')
if proof['2'].get('missing_reasons') in (10,14) and 'gc_world_missing' in proof['3']['adapter_bypasses_refused']:
    paths, notes = changes['src/world.rs']
    changes['src/world.rs'] = (paths + ' missing.lsrk require.lsrk',
        notes + ' K formats missing component diagnostics and replays required Transform reads and writes.')
if proof['2'].get('pending_breaks', {}).get('rows') == 103:
    for source in ('src/world.rs', 'src/staged.rs'):
        paths, notes = changes[source]
        changes[source] = (paths + ' pending_breaks.lsrk',
            notes + ' K owns the pending pose break queue through the hierarchy drain.')
if proof['2'].get('break_pages', {}).get('rows') == 1032 and 'gc_pending_break_span' in proof['3']['adapter_bypasses_refused']:
    for source in ('src/world.rs', 'src/staged.rs'):
        paths, notes = changes[source]
        changes[source] = (paths + ' break_pages.lsrk', notes + ' K pages the queue using a u64 position.')
if proof['2'].get('break_owner', {}).get('rows') == 1032 and all(
        'owner_'+method in proof['3']['adapter_bypasses_refused'] for method in ('new','create','append','take','read')):
    for source in ('src/world.rs', 'src/staged.rs'):
        paths, notes = changes[source]
        changes[source] = (paths + ' break_owner.lsrk',
            notes + ' Each live page retains its entities in a K arena. Rust holds the session directory.')
if proof['2'].get('propagation', {}).get('rows') == 26 and all(
        f'gc_world_{op}_pose' in proof['3']['adapter_bypasses_refused'] for op in ('begin','finish','adopt')):
    paths, notes = changes['src/world.rs']
    changes['src/world.rs'] = (paths + ' propagation.lsrk',
        notes + ' K owns pose revision publication through propagation, rebuild and restore.')
if 'ordinals' in proof['2'] and 'gc_staging_bounds' in proof['3']['adapter_bypasses_refused']:
    paths, notes = changes['src/staged.rs']
    changes['src/staged.rs'] = (paths + ' ordinals.lsrk',
        notes.replace('selects registered columns', 'selects registered columns and checks both ordinal bounds'))
if proof['2'].get('staging_keys', {}).get('duplicates') == 384 and all(
        name in proof['3']['adapter_bypasses_refused'] for name in ('gc_stage_admit', 'gc_stage_finish')):
    paths, notes = changes['src/staged.rs']
    changes['src/staged.rs'] = (paths + ' staging_keys.lsrk',
        notes + ' K refuses duplicate ordinals per column before decoding and publishes on success.')
if proof['2'].get('stage_owner', {}).get('rows') == 704 and all(
        'stage_owner_'+method in proof['3']['adapter_bypasses_refused'] for method in ('new','create','admit','finish')):
    paths, notes = changes['src/staged.rs']
    changes['src/staged.rs'] = (paths + ' stage_owner.lsrk',
        notes + ' A K arena retains occupancy across calls for each physical column.')
if proof['2'].get('column_owner', {}).get('rows') == 92 and all(
        'column_owner_'+method in proof['3']['adapter_bypasses_refused'] for method in ('new','create','add','find')):
    paths, notes = changes['src/staged.rs']
    changes['src/staged.rs'] = (paths + ' column_owner.lsrk',
        notes + ' K retains the saved directory across lookups in the same schema.')
if proof['2'].get('list_owner', {}).get('lookups') == 75 and all(
        'list_owner_'+method in proof['3']['adapter_bypasses_refused'] for method in ('new','create','register','slot')):
    paths, notes = changes['src/resources.rs']
    changes['src/resources.rs'] = (paths + ' list_owner.lsrk',
        notes + ' A K arena keeps resource list ids and bases in registration order.')
if proof['2'].get('guard_owner', {}).get('rows') == 972 and all(
        'guard_owner_'+method in proof['3']['adapter_bypasses_refused'] for method in ('new','create','register','open','close')):
    paths, notes = changes['src/resources.rs']
    changes['src/resources.rs'] = (paths + ' guard_owner.lsrk',
        notes + ' K retains reader counts, writer holds and content flags through guard release.')
if proof['2'].get('cell_owner', {}).get('rows') == 96 and all(
        'cell_owner_'+method in proof['3']['adapter_bypasses_refused']
        for method in ('new','create','register','read','set','swap','cache')):
    paths, notes = changes['src/resources.rs']
    changes['src/resources.rs'] = (paths + ' cell_owner.lsrk',
        notes + ' A K arena retains each revision, tag and cached digest.')
if proof['2'].get('epochs', {}).get('failures') == 6 and 'gc_scratch_epoch' in proof['3']['adapter_bypasses_refused']:
    paths, notes = changes['src/scratch.rs']
    changes['src/scratch.rs'] = (paths + ' epochs.lsrk', notes + ' K refuses epoch exhaustion and emits the panic text.')
if proof['2'].get('scratch_owner', {}).get('rows') == 989 and all(
        'scratch_owner_'+method in proof['3']['adapter_bypasses_refused']
        for method in ('new','create','start','begin','take','give','snapshot')):
    paths, notes = changes['src/scratch.rs']
    changes['src/scratch.rs'] = (paths + ' scratch_owner.lsrk',
        notes + ' A K arena keeps each successful epoch and live ticket until the World releases it.')
if proof['2'].get('clone_failure', {}).get('retries') == 6 and 'gc_resource_write_claim' in proof['3']['adapter_bypasses_refused']:
    paths, notes = changes['src/resources.rs']
    changes['src/resources.rs'] = (paths + ' clone_failure.lsrk', notes + ' K refuses a still-shared guard after a clone panic.')
if proof['2'].get('missing_reasons') == 14 and 'gs_allocator_matches' in proof['3']['adapter_bypasses_refused']:
    paths, notes = changes['src/world.rs']
    changes['src/world.rs'] = (paths + ' vendor/game/store/store/allocator.lsrk',
        notes + ' K compares requested generations with the live allocator row.')
if proof['2'].get('seals', {}).get('rows') == 60 and 'gc_seal_claim' in proof['3']['adapter_bypasses_refused']:
    paths, notes = changes['src/resources.rs']
    changes['src/resources.rs'] = (paths + ' seals.lsrk', notes + ' K enforces content writes and sealed digest reads.')
if proof['2'].get('cells', {}).get('rows') == 96 and all(
        'gc_cell_'+op in proof['3']['adapter_bypasses_refused'] for op in ('set','swap','cache')):
    paths, notes = changes['src/resources.rs']
    changes['src/resources.rs'] = (paths + ' cells.lsrk', notes + ' K owns presence through exchange, encoding, hashing and restore.')
if 'capability_errors_sha256' in proof['2']:
    paths, notes = changes['src/world.rs']
    changes['src/world.rs'] = (paths, notes + ' K formats absent capability diagnostics.')
if 'string_resources' in proof['2']:
    paths, notes = changes['src/resources.rs']
    changes['src/resources.rs'] = (paths + ' string_resources.lsrk',
        notes + ' K owns retained String values, encoding and digests in a specialized replay.')
if 'resource_refusals' in proof['2']:
    paths, notes = changes['src/resources.rs']
    if 'gc_resource_unlisted' in proof['3']['adapter_bypasses_refused']:
        notes += ' K reports the absent registration list.'
    changes['src/resources.rs'] = (paths + ' resource_text.lsrk', notes + ' K formats access refusals.')
# The aggregate check exercises these clients separately from the
# adapter. Describe the added sources without advancing a World rung.
paths, notes = changes['src/staged.rs']
changes['src/staged.rs'] = (
    paths + ' ../shared/worldbatch.lsrk ../shared/stagebatch.lsrk ../shared/rowread.lsrk ../shared/detached.lsrk',
    notes.replace('Rust still decodes arbitrary saved rows.',
                  'The aggregate check combines two declared shapes with detached Store pages, entity reuse and break publication. '
                  'The running adapter still uses Rust to decode arbitrary saved rows.'))
paths, notes = changes['src/resources.rs']
changes['src/resources.rs'] = (
    paths + ' ../shared/resourceedit.lsrk ../shared/capture.lsrk ../shared/resourcewire.lsrk ../shared/payload.lsrk',
    notes + ' The aggregate check edits Table, Blob and Seen elements across checkpoint restores.')
if proof['2'].get('ordinary', {}).get('native_refused') == ['skip', 'replace']:
    paths, notes = changes['tests/dense/twins.rs']
    changes['tests/dense/twins.rs'] = (paths + ' ../shared/look_buffer.lsrk',
        notes + ' K owns retained Shown values, generation checks, replacement and release.')
for row in rows:
    path = row['rust_path']
    row['rung'] = '3' if path in proof['3']['files'] else '2'
    name = path.removeprefix('game/core/')
    if (name == 'tests/miri.rs' and proof['2'].get('page_refusals', {}).get('cases') == 2
            and proof['2'].get('drift_derived', {}).get('distances') == 1800
            and proof['2'].get('drift_derived', {}).get('breaks') == 150
            and proof['2'].get('drift_checkpoint', {}).get('restored_ticks') == [2, 3]
            and proof['2'].get('anchor_hashes', {}).get('pairs') == 4
            and proof['2']['guard_events'] == 373 and proof['2']['map_events'] == 242
            and 'owned' in proof['2'] and path not in proof['2']['partial']):
        row['status'] = 'replayed'
    if (name == 'tests/dense.rs' and proof['2'].get('permuted', {}).get('visits') == 73640
            and proof['2'].get('dense_interrupt', {}).get('panic_bytes') == 180
            and proof['2']['dense_readers']['frames'] == 160 and proof['2']['dense_checkpoints']['steps'] == 1959
            and proof['2']['dense_saves']['files'] == 16 and proof['2']['dense_reloads']['resumed_hashes'] == 1824
            and proof['2']['ordinary']['shown_per_form'] == 9092 and proof['2']['order']['cases'] == 35
            and proof['2']['fallback_rows'] == 16380 and proof['2']['fallback_costs'] == 3
            and path not in proof['2']['partial']):
        row['status'] = 'replayed'
    if (name == 'tests/dense/twins.rs' and 'dense_interrupt' in proof['2'] and 'dense_readers' in proof['2']
            and proof['2'].get('ordinary', {}).get('shown_per_form') == 9092 and path not in proof['2']['partial']):
        row['status'] = 'replayed'
    if (name == 'tests/scratch.rs' and 'scratch_restore' in proof['2']
            and 'computed_scratch_hashes' in proof['2'] and proof['2']['callback_events'] == 193
            and proof['2'].get('scratch_attribution', {}).get('explicit_rust_failures') == 1
            and path not in proof['2']['partial']):
        row['status'] = 'replayed'
    if (name == 'tests/scratch_boundaries.rs' and 'scratch_edges' in proof['2']
            and proof['2']['callback_events'] == 193 and path not in proof['2']['partial']):
        row['status'] = 'replayed'
    if (name == 'tests/cow_paging_020.rs' and 'notes_frame' in proof['2']
            and 'large_snapshots' in proof['2']['copy'] and 'map_snapshots' in proof['2']
            and path not in proof['2']['partial']):
        row['status'] = 'replayed'
    if name in changes:
        extra, row['notes'] = changes[name]
        paths = list(dict.fromkeys((row['k_paths']+' '+extra).split()))
        assert all((root/p).is_file() for p in paths), paths
        row['k_paths'] = ' '.join(paths)
with (root/'coverage.csv').open('w', newline='') as stream:
    writer = csv.DictWriter(stream, fieldnames=rows[0].keys(), lineterminator='\n')
    writer.writeheader()
    writer.writerows(rows)
