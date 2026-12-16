"""Write the World receipt at the end of the clean group check."""
from pathlib import Path
import hashlib
import json
import os
import platform
import sys
import re

root = Path(__file__).resolve().parents[1]


def lean(name):
    v = json.loads(Path(name + '.json').read_text())
    assert v['ok'] and v['lean_certify_ok'] and v['verification_mode'] == 'lean4'
    approved, total = v['lean_approved_sites'], v['lean_total_sites']
    return dict(approved=approved, total=total, residual=total-approved)


def integrated(package):
    log = Path(package + '.log').read_text()
    results = re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored;', log)
    assert results and sum(int(p) for p, _ in results)
    return dict(passed=sum(int(p) for p, _ in results),
                ignored=sum(int(i) for _, i in results), failed=0)


def digest(name):
    return hashlib.sha256(Path(name).read_bytes()).hexdigest()


assert '1 passed; 0 failed' in Path('transform/rust.log').read_text()
assert '2/2 passed' in Path('transform/tests.log').read_text()
assert 'Transform replay result 0' in Path('transform/wasm.log').read_text()
assert digest('transform/transform.bin') == (root/'oracle/transform/transform.sha256').read_text().split()[0]
transform_rows = Path('transform/transform.bin').stat().st_size // 100
assert transform_rows == 360
transform_edits = [line.split()[1] for line in Path('transform/mutations.log').read_text().splitlines()
                   if line.startswith('rejected ')]
assert len(set(transform_edits)) == len(transform_edits) == 14
assert '3 passed; 0 failed' in Path('fallback/rust.log').read_text()
assert '4/4 passed' in Path('fallback/fallback-tests.log').read_text()
assert '1/1 passed' in Path('fallback/cost-tests.log').read_text()
for suite in ('fallback', 'cost'):
    assert f'{suite} replay result 0' in Path(f'fallback/{suite}-wasm.log').read_text()
assert digest('fallback/fallback.bin') == (root/'oracle/fallback/fallback.sha256').read_text().split()[0]
fallback_rows = Path('fallback/fallback.bin').stat().st_size // 216 * 4
fallback_costs = len(Path('fallback/cost.bin').read_bytes()) // 64
assert fallback_rows == 16380 and fallback_costs == 3
fallback_edits = [line.split()[1] for line in Path('fallback/mutations.log').read_text().splitlines()
                  if line.startswith('rejected ')]
assert len(set(fallback_edits)) == len(fallback_edits) == 16
assert '1 passed; 0 failed' in Path('transform_guard/rust.log').read_text()
assert '3/3 passed' in Path('transform_guard/tests.log').read_text()
assert 'Transform replay result 0' in Path('transform_guard/wasm.log').read_text()
assert digest('transform_guard/changes.bin') == (root/'oracle/transform_guard/changes.sha256').read_text().split()[0]
change_rows = Path('transform_guard/changes.bin').stat().st_size // 96
assert change_rows == 293
change_edits = [line.split()[1] for line in Path('transform_guard/mutations.log').read_text().splitlines()
                if line.startswith('rejected ')]
assert len(set(change_edits)) == len(change_edits) == 14
callback_events = len(Path('callbacks/callbacks.txt').read_text().splitlines())
assert callback_events == 193 and '9 passed; 0 failed; 1 ignored' in Path('callbacks/rust.log').read_text()
assert 'Wasm matched callbacks.bin' in Path('wasm.log').read_text()
callback_tests = re.search(r'(\d+)/(\d+) passed', Path('callbacks/tests.log').read_text())
assert callback_tests and callback_tests[1] == callback_tests[2] == '2'
callback_edits = [line.split()[1] for line in Path('callbacks/mutations.log').read_text().splitlines()
                  if line.startswith('rejected ')]
assert len(set(callback_edits)) == len(callback_edits) == 19
hash_actions = json.loads(Path('hash-counts.json').read_text())
assert hash_actions == {'1': 4, '2': 92, '3': 19, '4': 79}
assert Path('hash.log').read_text().count('2 passed; 0 failed') == 2
assert '1 passed; 0 failed' in Path('hash-seed.log').read_text()
assert 'Wasm matched hash.bin' in Path('wasm.log').read_text()
assert '3/3 passed' in Path('hash-tests.log').read_text()
hash_edits = [line.split()[1] for line in Path('hash-mutants.log').read_text().splitlines()
              if line.startswith('rejected ')]
assert len(set(hash_edits)) == len(hash_edits) == 16
construction = json.loads(Path('construct/counts.json').read_text())
assert construction == dict(opens=20, refused=13, calls=36)
assert '1 passed; 0 failed' in Path('construct/rust.log').read_text()
assert 'Wasm matched construct/construct.bin' in Path('wasm.log').read_text()
assert '2/2 passed' in Path('construct/tests.log').read_text()
construct_edits = [line.split()[1] for line in Path('construct/mutations.log').read_text().splitlines()
                   if line.startswith('rejected ')]
assert len(set(construct_edits)) == len(construct_edits) == 12
capabilities = json.loads(Path('capabilities/counts.json').read_text())
assert capabilities == dict(searches=102, refused=62, r=150, w=19)
assert '4 passed; 0 failed' in Path('capabilities/rust.log').read_text()
assert 'Wasm matched capabilities/capabilities.bin' in Path('wasm.log').read_text()
assert '3/3 passed' in Path('capabilities/tests.log').read_text()
capability_edits = [line.split()[1] for line in Path('capabilities/mutations.log').read_text().splitlines()
                    if line.startswith('rejected ')]
assert len(set(capability_edits)) == len(capability_edits) == 16
missing_caps = Path('capabilities/capability_reasons.txt').read_bytes()
assert missing_caps == (root/'oracle/capabilities/capability_reasons.txt').read_bytes()
assert len(missing_caps.splitlines()) == capabilities['refused']
assert Path('access/capability_reasons.txt').read_bytes() == missing_caps
assert Path('capabilities/capabilities.bin').stat().st_size == 7208
assert '1 passed; 0 failed' in Path('difference/rust.log').read_text()
assert '1 passed; 0 failed' in Path('access/difference.log').read_text()
assert digest('access/differences.txt') == digest('difference/differences.txt')
assert 'Wasm matched difference/differences.bin' in Path('wasm.log').read_text()
assert '2/2 passed' in Path('difference/tests.log').read_text()
diff_count = len(Path('difference/differences.txt').read_text().splitlines())
assert diff_count == 13
diff_edits = [line.split()[1] for line in Path('difference/mutations.log').read_text().splitlines()
              if line.startswith('rejected ')]
assert len(set(diff_edits)) == len(diff_edits) == 12
assert '1 passed; 0 failed' in Path('drift/rust.log').read_text()
assert '2/2 passed' in Path('drift/tests.log').read_text()
assert 'Drift replay result 0' in Path('drift/wasm.log').read_text()
assert digest('drift/drift.bin') == (root/'oracle/drift/drift.sha256').read_text().split()[0]
drift_rows = Path('drift/drift.bin').stat().st_size // 4816 * 150
assert drift_rows == 1800
drift_edits = [line.split()[1] for line in Path('drift/mutations.log').read_text().splitlines()
               if line.startswith('rejected ')]
assert len(set(drift_edits)) == len(drift_edits) == 30
assert Path('drift/expected.bin').stat().st_size == 12 * (4816 + 16 + 600)
assert Path('drift/reach.bin').stat().st_size == 7200
assert Path('drift/published.bin').stat().st_size == 2496
assert [digest('drift/'+p) for p in ('reach.bin','published.bin')] == [
    line.split()[0] for line in (root/'oracle/drift/derived.sha256').read_text().splitlines()]
assert '1/1 passed' in Path('drift/published-tests.log').read_text()
assert 'Drift publication result 0' in Path('drift/published-wasm.log').read_text()
derived_edits = [line.split()[1] for line in Path('drift/derived-mutations.log').read_text().splitlines()
                 if line.startswith('rejected ')]
assert len(set(derived_edits)) == len(derived_edits) == 12
assert '2/2 passed' in Path('drift/frame-tests.log').read_text()
assert 'Drift frame result 0' in Path('drift/frame-wasm.log').read_text()
assert 'Drift wide result 0' in Path('drift/wide-wasm.log').read_text()
assert Path('drift/compact.save').stat().st_size == 3551
assert Path('drift/wide.bin').stat().st_size == 3567
assert digest('drift/compact.save') == (root/'oracle/drift/frame.sha256').read_text().splitlines()[1].split()[0]
narrow = Path('drift/narrow.save').read_bytes()
assert len(narrow) == 4227
assert digest('drift/narrow.save') == (root/'oracle/drift/frame.sha256').read_text().split()[0]
assert narrow[614:635] == Path('drift/args.bin').read_bytes()
assert narrow[4032:4191] == Path('drift/script.bin').read_bytes()
frame_edits = [line.split()[1] for line in Path('drift/frame-mutations.log').read_text().splitlines()
               if line.startswith('rejected ')]
assert len(set(frame_edits)) == len(frame_edits) == 16
notes = Path('notes')
notes_hashes = (notes/'notes.hashes').read_text().split()
assert len(notes_hashes) == 2 and notes_hashes == (root/'oracle/notes/notes.hashes').read_text().split()
assert digest('notes/notes.save') == (root/'oracle/notes/notes.sha256').read_text().split()[0]
notes_size = (notes/'notes.save').stat().st_size
assert (notes/'notes.bin').stat().st_size == notes_size + len(notes_hashes)*8
assert f'Wasm matched {notes_size+16} Notes bytes' in (notes/'wasm.log').read_text()
notes_edits = [line.split()[1] for line in (notes/'mutations.log').read_text().splitlines()
               if line.startswith('rejected ')]
assert len(set(notes_edits)) == len(notes_edits) == 12
entities = json.loads(Path('entities/counts.json').read_text())
assert entities == dict(begin=6, spawn=27, despawn=11, put=36, save=6, load=6, prune=6, after=6)
assert '3 passed; 0 failed' in Path('entities/rust.log').read_text()
assert '3/3 passed' in Path('entities/wide.log').read_text()
for case in ('full', 'short', 'callbacks'):
    assert f'Wasm matched {case}' in Path('entities/wide-wasm.log').read_text()
wide_edits = [line.split()[1] for line in Path('entities/wide-mutants.log').read_text().splitlines()
              if line.startswith('rejected ')]
assert len(set(wide_edits)) == len(wide_edits) == 12
wide_rows = len(Path('entities/ergonomics.txt').read_text().splitlines())
assert wide_rows == 29
assert 'Wasm matched entities/entities.bin' in Path('wasm.log').read_text()
assert '7/7 passed' in Path('entities/tests.log').read_text()
entity_edits = [line.split()[1] for line in Path('entities/mutations.log').read_text().splitlines()
                if line.startswith('rejected ')]
assert len(set(entity_edits)) == len(entity_edits) == 10
proof = json.loads(Path('proof-counts.json').read_text())
assert proof == dict(start=14, done=7, mismatch=7, tick=37, open=37, clear_opened=37, load=37,
                     clear_loaded=37, step_loaded=37, step_opened=37, step_kept=37, kept=37,
                     loaded=37, opened=37, drop_loaded=37, drop_opened=37)
assert '4 passed; 0 failed; 1 ignored' in Path('proof.log').read_text()
assert Path('wasm.log').read_text().splitlines().count('Wasm matched proof.bin') == 2
game_edits = [line.split()[1] for line in Path('games-mutants.log').read_text().splitlines()
              if line.startswith('rejected ')]
assert len(set(game_edits)) == len(game_edits) == 12
assert '2/2 passed' in Path('proof-tests.log').read_text()
proof_edits = [line.split()[1] for line in Path('proof-mutants.log').read_text().splitlines()
               if line.startswith('rejected ')]
assert len(set(proof_edits)) == len(proof_edits) == 21
history = Path('scratch_restore')
assert '1 passed; 0 failed' in (history/'record.log').read_text()
assert digest('scratch_restore/scratch.save') == (root/'oracle/scratch_restore/scratch.sha256').read_text().split()[0]
history_rows = (history/'hashes.txt').read_text().splitlines()
assert history_rows == (root/'oracle/scratch_restore/hashes.txt').read_text().splitlines()
history_bytes = (history/'scratch.save').stat().st_size
history_total = (history/'example.bin').stat().st_size
assert history_total == history_bytes + len(history_rows)*32
assert f'Wasm matched {history_total} example restore bytes' in (history/'wasm.log').read_text()
history_edits = [line.split()[1] for line in (history/'mutations.log').read_text().splitlines()
                 if line.startswith('rejected ')]
assert len(set(history_edits)) == len(history_edits) == 10
stage_dir = Path('stage_frames_check')
stage_rows = Path('stage_hashes.txt').read_text().splitlines()
assert len(stage_rows) == 6 and stage_rows == (root/'oracle/stage_frames/stage_hashes.txt').read_text().splitlines()
assert digest('stage_frames') == (root/'oracle/stage_frames/frames.sha256').read_text().split()[0]
stage_bytes = Path('stage_frames').stat().st_size
stage_count, remainder = divmod(stage_bytes, 524)
assert stage_count == 2 and remainder == 0
stage_size = (stage_dir/'stage.bin').stat().st_size
assert stage_size == 2456 and f'Wasm matched {stage_size} staging bytes' in (stage_dir/'wasm.log').read_text()
stage_edits = [line.split()[1] for line in (stage_dir/'mutations.log').read_text().splitlines()
               if line.startswith('rejected ')]
assert len(set(stage_edits)) == len(stage_edits) == 10
edge_dir = Path('scratch_edges')
assert '2 passed; 0 failed' in (edge_dir/'record.log').read_text()
edge_rows = (edge_dir/'edges.txt').read_text().splitlines()
assert edge_rows == (root/'oracle/scratch_edges/edges.txt').read_text().splitlines()
edge_frames = [digest('scratch_edges/edge-'+str(i)) for i in range(3)]
assert len(set(edge_frames)) == 1
edge_size = (edge_dir/'edges.bin').stat().st_size
assert edge_size == 4 + 16*len(edge_rows) + (edge_dir/'edge-0').stat().st_size
assert f'Wasm matched {edge_size} scratch boundary bytes' in (edge_dir/'wasm.log').read_text()
edge_edits = [line.split()[1] for line in (edge_dir/'mutations.log').read_text().splitlines()
              if line.startswith('rejected ')]
assert len(set(edge_edits)) == len(edge_edits) == 10
owned = json.loads(Path('owned/owned-counts.json').read_text())
assert owned == dict(start=2, end=2, share=4, read=204, alias=85, count=25, put=21, take=21, push=8)
assert '2 passed; 0 failed' in Path('owned/rust.log').read_text()
assert 'Wasm matched the owning row trace' in Path('owned/wasm.log').read_text()
assert '5/5 passed' in Path('owned/tests.log').read_text()
owned_edits = [line.split()[1] for line in Path('owned/mutations.log').read_text().splitlines()
               if line.startswith('rejected ')]
assert len(set(owned_edits)) == len(owned_edits) == 19
directory = json.loads(Path('directory-counts.json').read_text())
assert directory == dict(binding=23, lookup=75, paged=9, content=5)
for part in ('directory.log', 'directory-content.log'):
    assert '2 passed; 0 failed' in Path(part).read_text()
assert '1 passed; 0 failed' in Path('directory-seed.log').read_text()
assert 'Wasm matched directory.bin' in Path('wasm.log').read_text()
assert '3/3 passed' in Path('directory-tests.log').read_text()
directory_edits = [line.split()[1] for line in Path('directory-mutants.log').read_text().splitlines()
                   if line.startswith('rejected ')]
assert len(set(directory_edits)) == len(directory_edits) == 13
assert '2/2 passed' in Path('list_owner/tests.log').read_text()
assert 'Wasm matched 8072 resource directory bytes' in Path('list_owner/wasm.log').read_text()
assert digest('list_owner/directory.bin') == digest('directory.bin')
list_edits = [line.split()[1] for line in Path('list_owner/mutations.log').read_text().splitlines()
              if line.startswith('rejected ')]
assert len(set(list_edits)) == len(list_edits) == 10
assert '2/2 passed' in Path('guard_owner/tests.log').read_text()
assert 'Wasm matched 46656 resource guard bytes' in Path('guard_owner/wasm.log').read_text()
assert digest('guard_owner/trace.bin') == digest('resources/seeded_resource_transactions.bin')
guard_owner_edits = [line.split()[1] for line in Path('guard_owner/mutations.log').read_text().splitlines()
                     if line.startswith('rejected ')]
assert len(set(guard_owner_edits)) == len(guard_owner_edits) == 15
writes = json.loads(Path('writes-counts.json').read_text())
assert writes == dict(marked=44, unique=42, repeat=28, replace=27, clone=9, early=1)
assert '4 passed; 0 failed' in Path('writes.log').read_text()
assert '1 passed; 0 failed' in Path('writes-seed.log').read_text()
assert 'Wasm matched writes.bin' in Path('wasm.log').read_text()
assert '4/4 passed' in Path('writes-tests.log').read_text()
write_edits = [line.split()[1] for line in Path('writes-mutants.log').read_text().splitlines()
               if line.startswith('rejected ')]
assert len(set(write_edits)) == len(write_edits) == 16
restores = json.loads(Path('restore-counts.json').read_text())
assert restores == dict(capture=33, restore=35, slots=66, fault=2, replaced=42)
assert '4 passed; 0 failed' in Path('restore.log').read_text()
assert '1 passed; 0 failed' in Path('restore.log').read_text()
assert '1 passed; 0 failed' in Path('restore-seed.log').read_text()
assert 'Wasm matched restore.bin' in Path('wasm.log').read_text()
assert '4/4 passed' in Path('restore-tests.log').read_text()
restore_edits = [line.split()[1] for line in Path('restore-mutants.log').read_text().splitlines()
                 if line.startswith('rejected ')]
assert len(set(restore_edits)) == len(restore_edits) == 20
fixed_counts = json.loads(Path('fixed_rows/counts.json').read_text())
assert len(fixed_counts['counts']) == 3
for counts in fixed_counts['counts']:
    assert len(counts) == 8 and sum(counts) >= 1_000_000 and all(counts[i]>0 for i in (0,2,3,4))
assert fixed_counts['counts'][2][7] and 0 < fixed_counts['committed'] < fixed_counts['published']
fixed_size = Path('fixed_rows/rows.bin').stat().st_size
fixed_cases = re.fullmatch(r'Rust recorded (\d+) attempts and (\d+) bytes\n', Path('fixed_rows/record.log').read_text())
assert fixed_cases and int(fixed_cases[2]) == fixed_size == 5236
fixed_events = int(fixed_cases[1])
assert fixed_events == 75
assert '3/3 passed' in Path('fixed_rows/tests.log').read_text()
assert f'Wasm matched {fixed_size} fixed row bytes' in Path('fixed_rows/wasm.log').read_text()
fixed_edits = [line.split()[1] for line in Path('fixed_rows/mutations.log').read_text().splitlines()
               if line.startswith('rejected ')]
assert len(set(fixed_edits)) == len(fixed_edits) == 16
string_runs = json.loads(Path('string_resources/counts.json').read_text())
string_sample = json.loads(Path('string_resources/sample.json').read_text())
assert len(string_runs['counts']) == 7 and sum(string_runs['counts']) == 192 and min(string_runs['counts'])>0
assert len(string_sample['counts']) == 2 and sum(string_sample['counts']) >= 1_000_000 and min(string_sample['counts'])>0
string_bytes = Path('string_resources/resources.bin').stat().st_size
assert string_bytes == string_runs['bytes'] == 5654
assert f'Wasm matched {string_bytes} string resource bytes' in Path('string_resources/wasm.log').read_text()
assert '2/2 passed' in Path('string_resources/tests.log').read_text()
string_edits = [line.split()[1] for line in Path('string_resources/mutations.log').read_text().splitlines()
                if line.startswith('rejected ')]
assert len(set(string_edits)) == len(string_edits) == 17
text_counts = json.loads(Path('text_rows/counts.json').read_text())
counts = text_counts['counts']
assert len(counts) == 11 and sum(counts) >= 1_000_000 and all(counts[i]>0 for i in (0,2,3,4,9,10))
assert 0 < text_counts['published'] <= text_counts['committed'] <= sum(counts)
text_size = Path('text_rows/rows.bin').stat().st_size
text_cases = re.fullmatch(r'Rust recorded (\d+) attempts and (\d+) bytes\n', Path('text_rows/record.log').read_text())
assert text_cases and int(text_cases[2]) == text_size == 1680
text_events = int(text_cases[1])
assert text_events == 28
assert '2/2 passed' in Path('text_rows/tests.log').read_text()
assert f'Wasm matched {text_size} string row bytes' in Path('text_rows/wasm.log').read_text()
text_edits = [line.split()[1] for line in Path('text_rows/mutations.log').read_text().splitlines()
              if line.startswith('rejected ')]
assert len(set(text_edits)) == len(text_edits) == 14
column_events = len(Path('columns.txt').read_text().splitlines())
assert column_events == 92 and '5 passed; 0 failed' in Path('columns.log').read_text()
assert 'Wasm matched columns.bin' in Path('wasm.log').read_text()
assert '2/2 passed' in Path('columns-tests.log').read_text()
column_edits = [line.split()[1] for line in Path('columns-mutants.log').read_text().splitlines()
                if line.startswith('rejected ')]
assert len(set(column_edits)) == len(column_edits) == 11
assert '2/2 passed' in Path('column_owner/tests.log').read_text()
assert 'Wasm matched 13856 saved column bytes' in Path('column_owner/wasm.log').read_text()
assert digest('column_owner/columns.bin') == digest('columns.bin')
column_owner_edits = [line.split()[1] for line in Path('column_owner/mutations.log').read_text().splitlines()
                      if line.startswith('rejected ')]
assert len(set(column_owner_edits)) == len(column_owner_edits) == 16
map_events = len(Path('maps/maps.txt').read_text().splitlines())
assert map_events == 242 and '2 passed; 0 failed' in Path('maps/rust.log').read_text()
assert 'Wasm matched the map trace' in Path('maps/map-wasm.log').read_text()
assert '2/2 passed' in Path('maps/map-tests.log').read_text()
map_edits = [line.split()[1] for line in Path('maps/map-mutations.log').read_text().splitlines()
             if line.startswith('rejected ')]
assert len(set(map_edits)) == len(map_edits) == 12
anchors = Path('anchors/anchors.bin')
assert anchors.stat().st_size == 72
assert 'Wasm matched four cached and uncached Anchor digests' in Path('anchors/wasm.log').read_text()
assert '1/1 passed' in Path('anchors/tests.log').read_text()
anchor_edits = [line.split()[1] for line in Path('anchors/mutations.log').read_text().splitlines()
                if line.startswith('rejected ')]
assert len(set(anchor_edits)) == len(anchor_edits) == 10
guard_events = len(Path('guards/holds.txt').read_text().splitlines())
assert guard_events == 373 and '8 passed; 0 failed' in Path('guards/rust.log').read_text()
assert 'Wasm matched the guard trace' in Path('guards/wasm.log').read_text()
guard_tests = re.search(r'(\d+)/(\d+) passed', Path('guards/tests.log').read_text())
assert guard_tests and guard_tests[1] == guard_tests[2] == '2'
guard_edits = [line.split()[1] for line in Path('guards/mutations.log').read_text().splitlines()
               if line.startswith('rejected ')]
assert len(set(guard_edits)) == len(guard_edits) == 16
assert '2/2 passed' in Path('page_reason/tests.log').read_text()
assert Path('page_reason/pages.bin').stat().st_size == 303
assert 'Wasm matched 303 page refusal bytes' in Path('page_reason/wasm.log').read_text()
page_edits = [line.split()[1] for line in Path('page_reason/mutations.log').read_text().splitlines()
              if line.startswith('rejected ')]
assert len(set(page_edits)) == len(page_edits) == 10
cow = json.loads(Path('cow/counts.json').read_text())
cow_tests = re.search(r'(\d+)/(\d+) passed', Path('cow/tests.log').read_text())
assert cow_tests and cow_tests[1] == cow_tests[2] == '14'
assert cow == dict(worlds=41, snapshots=150, small_worlds=12, small_snapshots=48,
                   large_worlds=29, large_snapshots=102)
assert cow['snapshots'] == cow['small_snapshots'] + cow['large_snapshots']
assert '3 passed; 0 failed' in Path('cow/rust.log').read_text()
for log in ('native-replay', 'wasm'):
    assert 'matched the full copy trace' in Path('cow', log+'.log').read_text()
cow_edits = [line.split()[1] for line in Path('cow/mutations.log').read_text().splitlines()
             if line.startswith('rejected ')]
assert len(set(cow_edits)) == len(cow_edits) == 20
order = json.loads(Path('order/counts.json').read_text())
assert order == dict(cases=35, visits=81020, ticks=244)
assert '3 passed; 0 failed' in Path('order/rust.log').read_text()
assert 'Wasm matched the order trace' in Path('order/wasm.log').read_text()
assert '2/2 passed' in Path('order/control.log').read_text()
emissions = Path('emission/observed.txt').read_text().splitlines()
assert emissions == (root/'oracle/emission/observed.txt').read_text().splitlines()
counts = emissions.pop().split()
assert counts[0] == 'counts'
emission_size = Path('emission/emission.bin').stat().st_size
assert f'Wasm matched {emission_size} emission trace bytes' in Path('emission/wasm.log').read_text()
emission_edits = [line.split()[1] for line in Path('emission/mutations.log').read_text().splitlines()
                  if line.startswith('rejected ')]
assert len(set(emission_edits)) == len(emission_edits) == 14
missing = Path('missing/observed.txt').read_text().splitlines()
assert len(missing) == 14 and missing == (root/'oracle/missing/observed.txt').read_text().splitlines()
assert Path('missing/reasons.bin').stat().st_size == 1602
assert 'Wasm matched 1602 refusal trace bytes' in Path('missing/wasm.log').read_text()
assert '3/3 passed' in Path('missing/tests.log').read_text()
missing_edits = [line.split()[1] for line in Path('missing/mutations.log').read_text().splitlines()
                 if line.startswith('rejected ')]
assert len(set(missing_edits)) == len(missing_edits) == 18
seal_rows = Path('seals/observed.txt').read_text().splitlines()
assert seal_rows == (root/'oracle/seals/observed.txt').read_text().splitlines()
seal_kinds = {k: sum(row.split()[4][0] == k for row in seal_rows) for k in 'nbs'}
assert len(seal_rows) == 60 and seal_kinds == {'n':30, 'b':9, 's':21}
assert Path('seals/requests.bin').stat().st_size == 2118
assert 'Wasm matched 2118 resource seal bytes' in Path('seals/wasm.log').read_text()
assert '2/2 passed' in Path('seals/tests.log').read_text()
seal_edits = [line.split()[1] for line in Path('seals/mutations.log').read_text().splitlines()
              if line.startswith('rejected ')]
assert len(set(seal_edits)) == len(seal_edits) == 17
cell_rows = Path('cells/observed.txt').read_text().splitlines()
assert cell_rows == (root/'oracle/cells/observed.txt').read_text().splitlines()
cell_events = [sum(row.split()[0]==str(op) for row in cell_rows) for op in range(6)]
assert cell_events == [14,24,8,14,22,14]
absences = sum(row.split()[2]=='0' for row in cell_rows)
assert len(cell_rows) == 96 and absences == 29
assert Path('cells/requests.bin').stat().st_size == 1824
assert 'Wasm matched 1824 resource cell bytes' in Path('cells/wasm.log').read_text()
assert '2/2 passed' in Path('cells/tests.log').read_text()
cell_edits = [line.split()[1] for line in Path('cells/mutations.log').read_text().splitlines()
              if line.startswith('rejected ')]
assert len(set(cell_edits)) == len(cell_edits) == 15
assert '2/2 passed' in Path('cells/owner/tests.log').read_text()
assert 'Wasm matched 1824 resource cell bytes' in Path('cells/owner/wasm.log').read_text()
assert digest('cells/owner/requests.bin') == digest('cells/requests.bin')
cell_owner_edits = [line.split()[1] for line in Path('cells/owner/mutations.log').read_text().splitlines()
                    if line.startswith('rejected ')]
assert len(set(cell_owner_edits)) == len(cell_owner_edits) == 17
clone_rows = Path('clone_failure/observed.txt').read_text().splitlines()
assert clone_rows == (root/'oracle/clone_failure/observed.txt').read_text().splitlines()
clone_retries = sum(line.endswith(" smade this world's own above") for line in clone_rows)
assert len(clone_rows) == 18 and clone_retries == 6
assert sum(line.endswith(' bclone cancelled') for line in clone_rows) == 3
assert Path('clone_failure/requests.bin').stat().st_size == 153
assert 'Wasm matched 153 clone failure bytes' in Path('clone_failure/wasm.log').read_text()
assert '2/2 passed' in Path('clone_failure/tests.log').read_text()
clone_edits = [line.split()[1] for line in Path('clone_failure/mutations.log').read_text().splitlines()
               if line.startswith('rejected ')]
assert len(set(clone_edits)) == len(clone_edits) == 10
epoch_rows = Path('epochs/observed.txt').read_text().splitlines()
assert epoch_rows == (root/'oracle/epochs/observed.txt').read_text().splitlines()
epoch_failures = sum(line.endswith(' sscratch epochs exhausted') for line in epoch_rows)
assert len(epoch_rows) == 21 and epoch_failures == 6
assert Path('epochs/requests.bin').stat().st_size == 381
assert 'Wasm matched 381 epoch bytes' in Path('epochs/wasm.log').read_text()
assert '2/2 passed' in Path('epochs/tests.log').read_text()
epoch_edits = [line.split()[1] for line in Path('epochs/mutations.log').read_text().splitlines()
               if line.startswith('rejected ')]
assert len(set(epoch_edits)) == len(epoch_edits) == 8
key_rows = Path('staging_keys/observed.txt').read_text().splitlines()
assert key_rows == (root/'oracle/staging_keys/observed.txt').read_text().splitlines()
key_answers = [line.split(' ',4)[4] for line in key_rows]
assert len(key_rows) == 704 and [key_answers.count(k) for k in ('ok','end')] == [160,160]
duplicates = key_answers.count('a row staged once|offset 0 does not hold a row staged once')
assert duplicates == 384 and Path('staging_keys/requests.bin').stat().st_size == 4241
assert 'Wasm matched 4241 staging key bytes' in Path('staging_keys/wasm.log').read_text()
assert '2/2 passed' in Path('staging_keys/tests.log').read_text()
key_edits = [line.split()[1] for line in Path('staging_keys/mutations.log').read_text().splitlines()
             if line.startswith('rejected ')]
assert len(set(key_edits)) == len(key_edits) == 16
assert digest('staging_keys/owner/requests.bin') == digest('staging_keys/requests.bin')
assert 'Wasm matched 4241 staging key bytes' in Path('staging_keys/owner/wasm.log').read_text()
assert '3/3 passed' in Path('staging_keys/owner/tests.log').read_text()
stage_owner_edits = [line.split()[1] for line in Path('staging_keys/owner/mutations.log').read_text().splitlines()
                     if line.startswith('rejected ')]
assert len(set(stage_owner_edits)) == len(stage_owner_edits) == 16
pose_rows = Path('propagation/observed.txt').read_text().splitlines()
assert pose_rows == (root/'oracle/propagation/observed.txt').read_text().splitlines()
assert [sum(row.startswith(f'{n} ') for row in pose_rows) for n in range(3)] == [20, 3, 3]
assert len(pose_rows) == 26 and Path('propagation/requests.bin').stat().st_size == 858
assert 'Wasm matched 858 pose cursor bytes' in Path('propagation/wasm.log').read_text()
assert '2/2 passed' in Path('propagation/tests.log').read_text()
pose_edits = [line.split()[1] for line in Path('propagation/mutations.log').read_text().splitlines()
              if line.startswith('rejected ')]
assert len(set(pose_edits)) == len(pose_edits) == 11
ordinal_rows = Path('ordinals/observed.txt').read_text().splitlines()
assert ordinal_rows == (root/'oracle/ordinals/observed.txt').read_text().splitlines()
ordinal_kinds = [row.split('\t')[3][0] for row in ordinal_rows]
assert len(ordinal_rows) == 96 and [ordinal_kinds.count(k) for k in '-bs'] == [28,34,34]
ordinal_size = Path('ordinals/requests.bin').stat().st_size
assert ordinal_size == 4786
assert f'Wasm matched {ordinal_size} ordinal bytes' in Path('ordinals/wasm.log').read_text()
assert '2/2 passed' in Path('ordinals/tests.log').read_text()
ordinal_edits = [line.split()[1] for line in Path('ordinals/mutations.log').read_text().splitlines()
                 if line.startswith('rejected ')]
assert len(set(ordinal_edits)) == len(ordinal_edits) == 9
paged_rows = Path('break_pages/observed.txt').read_text().splitlines()
assert paged_rows == (root/'oracle/break_pages/observed.txt').read_text().splitlines()
drains = [int(r.split()[2]) for r in paged_rows if len(r.split()) == 3]
assert drains == [0,256,517,1,257,1] and sum(drains)+len(drains) == len(paged_rows)
assert Path('break_pages/requests.bin').stat().st_size == 8328
assert 'Wasm matched 8328 paged break bytes' in Path('break_pages/wasm.log').read_text()
assert '2/2 passed' in Path('break_pages/tests.log').read_text()
paged_edits = [line.split()[1] for line in Path('break_pages/mutations.log').read_text().splitlines()
               if line.startswith('rejected ')]
assert len(set(paged_edits)) == len(paged_edits) == 10
assert digest('break_pages/owner/requests.bin') == digest('break_pages/requests.bin')
assert 'Wasm matched 8328 paged break bytes' in Path('break_pages/owner/wasm.log').read_text()
assert '2/2 passed' in Path('break_pages/owner/tests.log').read_text()
page_owner_edits = [line.split()[1] for line in Path('break_pages/owner/mutations.log').read_text().splitlines()
                    if line.startswith('rejected ')]
assert len(set(page_owner_edits)) == len(page_owner_edits) == 15
break_rows = Path('pending_breaks/observed.txt').read_text().splitlines()
assert break_rows == (root/'oracle/pending_breaks/observed.txt').read_text().splitlines()
assert len(break_rows) == 103 and sum(row.startswith('7 ') for row in break_rows) == 33
assert Path('pending_breaks/requests.bin').stat().st_size == 1236
assert 'Wasm matched 1236 pending break bytes' in Path('pending_breaks/wasm.log').read_text()
assert '3/3 passed' in Path('pending_breaks/tests.log').read_text()
break_edits = [line.split()[1] for line in Path('pending_breaks/mutations.log').read_text().splitlines()
               if line.startswith('rejected ')]
assert len(set(break_edits)) == len(break_edits) == 14
reasons = Path('resource_text/observed.txt').read_text().splitlines()
assert reasons == (root/'oracle/resource_text/observed.txt').read_text().splitlines()
assert len(reasons) == 16 and sum(line.startswith('5 ') for line in reasons) == 4
assert sum(line.startswith('6 ') for line in reasons) == 1
assert '2/2 passed' in Path('resource_text/tests.log').read_text()
resource_text_size = Path('resource_text/reasons.bin').stat().st_size
assert f'Wasm matched {resource_text_size} refusal trace bytes' in Path('resource_text/wasm.log').read_text()
resource_text_edits = [line.split()[1] for line in Path('resource_text/mutations.log').read_text().splitlines()
                  if line.startswith('rejected ')]
assert len(set(resource_text_edits)) == len(resource_text_edits) == 20
attribution = Path('attribution/observed.txt')
assert attribution.read_bytes() == (root/'oracle/attribution/observed.txt').read_bytes()
buffer_name, leak_name, tick, used, rendered = attribution.read_text().splitlines()
assert tick == '1' and used.split(',') == [buffer_name, leak_name]
assert '6 passed; 0 failed; 1 ignored' in Path('attribution/rust.log').read_text()
ignored = Path('attribution/ignored.log').read_text()
assert '0 passed; 1 failed' in ignored
assert 'left: ' + json.dumps([buffer_name, leak_name]) in ignored
assert 'right: ' + json.dumps([leak_name]) in ignored
assert 'Wasm matched 207 attribution bytes' in Path('attribution/wasm.log').read_text()
assert Path('attribution/fault.bin').stat().st_size == 207
attribution_edits = [line.split()[1] for line in Path('attribution/mutations.log').read_text().splitlines()
                     if line.startswith('rejected ')]
assert len(set(attribution_edits)) == len(attribution_edits) == 8
message_trace = Path('diagnostics/message.bin')
message_size = message_trace.stat().st_size
assert message_trace.read_bytes() == (root/'oracle/diagnostics/message.bin').read_bytes()
assert f'Wasm matched {message_size} message trace bytes' in Path('diagnostics/wasm.log').read_text()
scalar_count = int(re.fullmatch(r'Matched (\d+) Unicode scalars', Path('diagnostics/native.log').read_text().strip())[1])
assert scalar_count == 0x110000 - 0x800
message_edits = [line.split()[1] for line in Path('diagnostics/mutations.log').read_text().splitlines()
                 if line.startswith('rejected ')]
assert len(set(message_edits)) == len(message_edits) == 20
busy = Path('diagnostics/busy.txt').read_bytes()
assert busy == (root/'oracle/diagnostics/busy.txt').read_bytes()
assert len(busy.splitlines()) == 3
busy_size = Path('diagnostics/busy.bin').stat().st_size
assert f'Wasm matched {busy_size} nested scratch bytes' in Path('diagnostics/wasm.log').read_text()
order_tests = re.search(r'(\d+)/(\d+) passed', Path('order/tests.log').read_text())
assert order_tests and order_tests[1] == order_tests[2] == '36'
order_edits = [line.split()[1] for line in Path('order/mutations.log').read_text().splitlines()
               if line.startswith('rejected ')]
assert len(set(order_edits)) == len(order_edits) == 18
assert '3 passed; 0 failed' in Path('permuted/rust.log').read_text()
assert '1/1 passed' in Path('permuted/tests.log').read_text()
for log in ('native-replay', 'wasm'):
    assert 'matched 48 Twins visits and 24 paired hashes' in Path(f'permuted/{log}.log').read_text()
permuted_rows = [list(map(int, row.split())) for row in Path('permuted/visits.txt').read_text().splitlines()]
assert len(permuted_rows) == 54 and permuted_rows[::9] == [[12,29,4,0]] + [[1600,i,4,0] for i in range(1,6)]
permuted_visits = sum(c+t for j, (_,c,t,_) in enumerate(permuted_rows) if j%9)
assert permuted_visits == 73640
permuted_edits = [line.split()[1] for line in Path('permuted/mutations.log').read_text().splitlines()
                  if line.startswith('rejected ')]
assert len(set(permuted_edits)) == len(permuted_edits) == 12
assert '4 passed; 0 failed' in Path('interrupt/rust.log').read_text()
assert '2/2 passed' in Path('interrupt/tests.log').read_text()
for log in ('native-replay', 'wasm'):
    assert 'matched watches, skipped events and poison in two layouts' in Path(f'interrupt/{log}.log').read_text()
interrupt_edits = [line.split()[1] for line in Path('interrupt/mutations.log').read_text().splitlines()
                   if line.startswith('rejected ')]
assert len(set(interrupt_edits)) == len(interrupt_edits) == 18
panic_reasons = [row.split(' ',5)[5].encode() for row in Path('interrupt/panic.txt').read_text().splitlines()]
assert len(panic_reasons) == 4 and len(set(panic_reasons)) == 1 and len(panic_reasons[0]) == 180
for n in (12,1600):
    assert Path(f'interrupt/changes-{n}.bin').read_bytes()[80:] == panic_reasons[0]
assert '3 passed; 0 failed' in Path('readers/rust.log').read_text()
assert '4/4 passed' in Path('readers/tests.log').read_text()
for log in ('native-replay', 'wasm'):
    assert 'matched 160 frames and refused both unmarked runs' in Path(f'readers/{log}.log').read_text()
reader_edits = [line.split()[1] for line in Path('readers/mutations.log').read_text().splitlines()
                if line.startswith('rejected ')]
assert len(set(reader_edits)) == len(reader_edits) == 16
assert '4 passed; 0 failed' in Path('checkpoints/rust.log').read_text()
assert '3/3 passed' in Path('checkpoints/tests.log').read_text()
for log in ('native-replay', 'wasm'):
    assert 'matched 1959 steps and four first divergences' in Path(f'checkpoints/{log}.log').read_text()
checkpoint_edits = [line.split()[1] for line in Path('checkpoints/mutations.log').read_text().splitlines()
                    if line.startswith('rejected ')]
assert len(set(checkpoint_edits)) == len(checkpoint_edits) == 12
checkpoint_steps = sum(line.startswith('tick ') for path in Path('checkpoints').glob('trace-*-ordinary.txt')
                       for line in path.read_text().splitlines())
assert checkpoint_steps == 1959
saves = list(Path('checkpoints').glob('save-*'))
save_bytes = sum(p.stat().st_size for p in saves)
assert len(saves) == 16 and save_bytes == 332591
for log in ('native', 'wasm'):
    assert f'matched {len(saves)} saves and {save_bytes} bytes' in Path(f'checkpoints/{log}-save.log').read_text()
wire_edits = [line.split()[1] for line in Path('checkpoints/wire-mutations.log').read_text().splitlines()
              if line.startswith('rejected ')]
assert len(set(wire_edits)) == len(wire_edits) == 12
reload_hashes = sum(int(p.name.split('-')[1])-int(p.stem.split('-')[3])+1 for p in saves)
for log in ('native', 'wasm'):
    assert f'reloaded {len(saves)} saves and matched {reload_hashes} hashes' in Path(f'checkpoints/{log}-load.log').read_text()
load_edits = [line.split()[1] for line in Path('checkpoints/load-mutations.log').read_text().splitlines()
              if line.startswith('rejected ')]
assert len(set(load_edits)) == len(load_edits) == 12
generated_loads = json.loads(Path('checkpoints/generated.json').read_text())
assert generated_loads['accepted'] + generated_loads['refused'] >= 1_000_000
assert min(generated_loads['accepted'], generated_loads['refused']) > 0
dense = json.loads(Path('dense/counts.json').read_text())
dense_tests = re.search(r'(\d+)/(\d+) passed', Path('dense/dense-tests.log').read_text())
assert dense_tests and dense_tests[1] == dense_tests[2] == '16'
assert dense['native_and_wasm'] == dict(initial=21, ticks=1912, digests=6)
assert dense['three_arm'] == dict(initial=15, ticks=108, digests=1)
for log in ('native-replay', 'wasm'):
    assert 'matched 21 initial worlds, 1912 steps and 6 dense digests' in Path('dense', log+'.log').read_text()
dense_edits = [line.split()[1] for line in Path('dense/dense-edits.log').read_text().splitlines()
               if line.startswith('rejected ')]
assert len(set(dense_edits)) == len(dense_edits) == 27
ordinary_edits = [line.split()[1] for line in Path('ordinary/mutations.log').read_text().splitlines()
                  if line.startswith('rejected ')]
assert len(set(ordinary_edits)) == len(ordinary_edits) == 19
assert {'skip','answer','release'} <= set(ordinary_edits)
sys.path.insert(0, str(root.parent/'oracle'))
from shared import internal
assert internal(root.parent/'shared/look_buffer.lsrk') in Path('ordinary/driver.lsrk').read_text()
for fault in ('skip', 'replace'):
    assert 'Shown publication' in Path(f'ordinary/{fault}-control.log').read_text()
assert '25/25 passed' in Path('ordinary/tests.log').read_text()
for log in ('native-replay', 'wasm'):
    assert 'matched 1912 ordinary steps, 9092 Shown rows per form and 4 watch cases with 6 digests' in Path('ordinary', log+'.log').read_text()
shown_sizes = [(Path('ordinary')/f'shown-{i}.bin').stat().st_size for i in range(6)]
assert shown_sizes == [60, 180, 300, 1260, 61620, 118780]
shown_sha = [digest(f'ordinary/shown-{i}.bin') for i in range(6)]
assert shown_sha == [line.split()[0] for line in (root/'oracle/ordinary/shown.sha256').read_text().splitlines()]
ordinary_small = {'initial': 15, 'ticks': 108, 'watches': 2, 'shown_per_form': 78}
lending = json.loads(Path('lending.json').read_text())
assert len(lending) == 4 and '4 passed; 0 failed' in Path('lending.log').read_text()
lend_tests = re.search(r'(\d+)/(\d+) passed', Path('lend-tests.log').read_text())
assert lend_tests and lend_tests[1] == lend_tests[2]
resources = json.loads(Path('resources.json').read_text())
assert len(resources) == 5 and '6 passed; 0 failed' in Path('hooks.log').read_text()
assert '6 passed; 0 failed' in Path('access/resources.log').read_text()
assert '4 passed; 0 failed' in Path('access/lookup.log').read_text()
assert digest('access/resources.bin') == digest('resources.bin')
assert digest('access/capabilities.txt') == digest('capabilities/capabilities.txt')
res_tests = re.search(r'(\d+)/(\d+) passed', Path('res-tests.log').read_text())
assert res_tests and res_tests[1] == res_tests[2]
traces = json.loads(Path('staging.json').read_text())
loans = json.loads(Path('loans.json').read_text())
assert len(loans) == 10
loan_events = sum(sum(t['events'].values()) for t in loans.values())
assert loan_events == 989 and sum(t['worlds'] for t in loans.values()) == 80
assert '4/4 passed' in Path('scratch_owner/tests.log').read_text()
assert 'Wasm matched 9130 scratch loan bytes' in Path('scratch_owner/wasm.log').read_text()
assert Path('scratch_owner/trace.bin').stat().st_size == 9130
loan_owner_edits = [line.split()[1] for line in Path('scratch_owner/mutations.log').read_text().splitlines()
                    if line.startswith('rejected ')]
assert len(set(loan_owner_edits)) == len(loan_owner_edits) == 24
assert '9 passed; 0 failed; 1 ignored' in Path('loans.log').read_text()
assert len(traces) == 5 and 'seeded' in traces
assert '5 passed; 0 failed' in Path('fixtures.log').read_text()
mutations = [line.split()[1] for line in Path('mutations.log').read_text().splitlines()
             if line.startswith('rejected ')]
res_mutations = [line.split()[1] for line in Path('res-mutants.log').read_text().splitlines()
                 if line.startswith('rejected ')]
assert len(set(mutations)) == len(mutations) >= 47
assert len(set(res_mutations)) == len(res_mutations) >= 42
lend_mutations = [line.split()[1] for line in Path('lend-mutants.log').read_text().splitlines()
                  if line.startswith('rejected ')]
assert len(set(lend_mutations)) == len(lend_mutations) >= 12
mutations += [f'lending_{name}' for name in lend_mutations]
mutations += [f'resource_{name}' for name in res_mutations]
mutations += [f'callback_{name}' for name in callback_edits]
mutations += [f'hash_{name}' for name in hash_edits]
mutations += [f'construct_{name}' for name in construct_edits]
mutations += [f'capability_{name}' for name in capability_edits]
mutations += [f'difference_{name}' for name in diff_edits]
mutations += [f'transform_{name}' for name in transform_edits]
mutations += [f'fallback_{name}' for name in fallback_edits]
mutations += [f'change_{name}' for name in change_edits]
mutations += [f'drift_derived_{name}' for name in derived_edits]
mutations += [f'drift_frame_{name}' for name in frame_edits]
mutations += [f'drift_{name}' for name in drift_edits]
mutations += [f'notes_{name}' for name in notes_edits]
mutations += [f'wide_{name}' for name in wide_edits]
mutations += [f'entity_{name}' for name in entity_edits]
mutations += [f'stage_frames_{name}' for name in stage_edits]
mutations += [f'scratch_edges_{name}' for name in edge_edits]
mutations += [f'scratch_restore_{name}' for name in history_edits]
mutations += [f'games_{name}' for name in game_edits]
mutations += [f'proof_{name}' for name in proof_edits]
mutations += [f'owned_{name}' for name in owned_edits]
mutations += [f'directory_{name}' for name in directory_edits]
mutations += [f'list_owner_{name}' for name in list_edits]
mutations += [f'guard_owner_{name}' for name in guard_owner_edits]
mutations += [f'write_{name}' for name in write_edits]
mutations += [f'restore_{name}' for name in restore_edits]
mutations += [f'string_resource_{name}' for name in string_edits]
mutations += [f'text_row_{name}' for name in text_edits]
mutations += [f'fixed_row_{name}' for name in fixed_edits]
mutations += [f'column_{name}' for name in column_edits]
mutations += [f'column_owner_{name}' for name in column_owner_edits]
mutations += [f'map_{name}' for name in map_edits]
mutations += [f'anchor_{name}' for name in anchor_edits]
mutations += [f'page_reason_{name}' for name in page_edits]
mutations += [f'guard_{name}' for name in guard_edits]
mutations += [f'cow_{name}' for name in cow_edits]
mutations += [f'attribution_{name}' for name in attribution_edits]
mutations += [f'seal_{name}' for name in seal_edits]
mutations += [f'cell_{name}' for name in cell_edits]
mutations += [f'cell_owner_{name}' for name in cell_owner_edits]
mutations += [f'clone_retry_{name}' for name in clone_edits]
mutations += [f'epoch_{name}' for name in epoch_edits]
mutations += [f'scratch_owner_{name}' for name in loan_owner_edits]
mutations += [f'stage_owner_{name}' for name in stage_owner_edits]
mutations += [f'stage_key_{name}' for name in key_edits]
mutations += [f'cursor_{name}' for name in pose_edits]
mutations += [f'ordinal_{name}' for name in ordinal_edits]
mutations += [f'break_owner_{name}' for name in page_owner_edits]
mutations += [f'paged_break_{name}' for name in paged_edits]
mutations += [f'pending_break_{name}' for name in break_edits]
mutations += [f'missing_{name}' for name in missing_edits]
mutations += [f'resource_text_{name}' for name in resource_text_edits]
mutations += [f'emission_{name}' for name in emission_edits]
mutations += [f'message_{name}' for name in message_edits]
mutations += [f'order_{name}' for name in order_edits]
mutations += [f'load_{name}' for name in load_edits]
mutations += [f'wire_{name}' for name in wire_edits]
mutations += [f'checkpoints_{name}' for name in checkpoint_edits]
mutations += [f'readers_{name}' for name in reader_edits]
mutations += [f'permuted_{name}' for name in permuted_edits]
mutations += [f'interrupt_{name}' for name in interrupt_edits]
mutations += [f'ordinary_{name}' for name in ordinary_edits]
mutations += [f'dense_{name}' for name in dense_edits]
tests = re.search(r'(\d+)/(\d+) passed', Path('tests.log').read_text())
assert tests and tests[1] == tests[2]
# Include the separate order controls. Keep the per-log counts in the
# receipt so adding a suite cannot silently change the meaning of the sum.
native_tests = {}
for path in ('tests', 'res-tests', 'lend-tests', 'dense/dense-tests', 'ordinary/tests', 'permuted/tests', 'interrupt/tests', 'readers/tests', 'checkpoints/tests', 'checkpoints/wire-tests', 'checkpoints/load-tests', 'diagnostics/tests', 'attribution/tests', 'emission/tests', 'resource_text/tests', 'missing/tests', 'pending_breaks/tests', 'break_pages/tests', 'break_pages/owner/tests', 'ordinals/tests', 'propagation/tests', 'staging_keys/tests', 'staging_keys/owner/tests', 'epochs/tests', 'scratch_owner/tests', 'clone_failure/tests', 'cells/tests', 'cells/owner/tests', 'seals/tests', 'order/tests',
             'order/control', 'fallback/fallback-tests', 'fallback/cost-tests', 'cow/tests', 'cow/large', 'entities/tests', 'entities/wide', 'notes/tests', 'transform/tests', 'transform_guard/tests', 'drift/tests', 'drift/frame-tests', 'drift/published-tests', 'anchors/tests', 'guards/tests', 'page_reason/tests', 'maps/map-tests', 'owned/tests',
             'callbacks/tests', 'construct/tests', 'capabilities/tests', 'difference/tests', 'games-tests', 'scratch_restore/tests', 'scratch_edges/tests', 'stage_frames_check/tests', 'proof-tests', 'hash-tests', 'restore-tests', 'columns-tests', 'column_owner/tests', 'fixed_rows/tests', 'text_rows/tests', 'string_resources/tests',
             'writes-tests', 'directory-tests', 'list_owner/tests', 'guard_owner/tests'):
    (passed, total), = re.findall(r'3-arm parity test .*?: (\d+)/(\d+) passed', Path(path+'.log').read_text())
    assert passed == total and int(total) > 0, path
    native_tests[path] = int(total)
assert native_tests['cow/large'] == cow['large_worlds']
generated_rows = json.loads(Path('generated/counts.json').read_text())
assert len(generated_rows['counts']) == 5 and min(generated_rows['counts']) > 0
assert sum(generated_rows['counts']) >= 1_000_000
assert generated_rows['committed'] >= generated_rows['transforms'] == generated_rows['counts'][0]
bypasses = json.loads(Path('bypass/refused.json').read_text())
assert bypasses and all(v for v in bypasses.values())
assert {'gs_allocator_matches', 'gs_listed_slot'} <= bypasses.keys()
assert {'gc_world_construct', 'gc_world_constructed'} <= bypasses.keys()
assert digest('bypass/control-factories.txt') == digest('construct/factories.txt')
assert bypasses['gc_staging_bounds']
for operation in ('set','swap','cache'):
    assert bypasses[f'gc_cell_{operation}'] == 'resource_cells'
for method in ('new','create','register','read','set','swap','cache'):
    assert bypasses['cell_owner_'+method] == 'resource_cells'
assert Path('cells/owner/driver.lsrk').read_bytes().startswith(Path('cell-owner/cell_owner.lsrk').read_bytes())
for method in ('new','create','append','take','read'):
    assert bypasses['owner_'+method] == 'paged_breaks'
assert bypasses['gc_pending_break_span'] == 'paged_breaks'
assert Path('break_pages/owner/driver.lsrk').read_bytes().startswith(Path('break-owner/break_owner.lsrk').read_bytes())
assert digest('break_pages/owner/fields.lsrk') == digest('break-owner/fields.lsrk')
assert bypasses['gc_resource_unlisted'] == 'resource_refusals'
for method in ('new','create','register','slot'):
    assert bypasses['list_owner_'+method] == 'resource_refusals'
assert bypasses['gs_listed_slot'] == 'resource_refusals'
for method in ('new','create','register','open','close'):
    assert bypasses['guard_owner_'+method] == 'resource_refusals'
assert bypasses['gc_resource_open'] and bypasses['gc_resource_close'] == 'resource_refusals'
assert Path('guard_owner/driver.lsrk').read_bytes().startswith(Path('guard-owner/guard_owner.lsrk').read_bytes())
assert Path('list_owner/driver.lsrk').read_bytes().startswith(Path('list-owner/list_owner.lsrk').read_bytes())
assert bypasses['gc_seal_claim'] == 'resource_seals'
assert bypasses['gc_resource_write_claim'] == 'failed_clone'
assert bypasses['gc_scratch_epoch'] == 'scratch_epochs'
for method in ('new','create','take','give'):
    assert bypasses['scratch_owner_'+method] == 'nested_scratch'
for method in ('start','begin','snapshot'):
    assert bypasses['scratch_owner_'+method] == 'scratch_epochs'
assert Path('scratch_owner/driver.lsrk').read_bytes().startswith(Path('scratch-owner/scratch_owner.lsrk').read_bytes())
for method in ('new','create','admit','finish'):
    assert bypasses['stage_owner_'+method] == 'staging_keys'
assert Path('staging_keys/owner/driver.lsrk').read_bytes().startswith(Path('stage-owner/stage_owner.lsrk').read_bytes())
for method in ('new','create','add','find'):
    assert bypasses['column_owner_'+method] == 'staging_keys'
assert Path('column_owner/driver.lsrk').read_bytes().startswith(Path('column-owner/column_owner.lsrk').read_bytes())
assert bypasses['gc_stage_admit'] == bypasses['gc_stage_finish'] == 'staging_keys'
for operation in ('begin','finish','adopt'):
    assert bypasses[f'gc_world_{operation}_pose'] == 'pose_revision'
assert bypasses['gc_scratch_busy'] == 'nested_scratch'
for function in ('words', 'push', 'take', 'entity'):
    assert bypasses['gc_pending_break_'+function] == 'break_publication'
assert bypasses['gc_world_capability_missing'] == 'boundary::missing_capability'
assert bypasses['gc_world_missing'] == bypasses['gs_allocator_matches'] == 'required_components'
assert 'gc_world_emission' in bypasses and 'gc_resource_reason' in bypasses
assert 'gc_scratch_text' in bypasses and 'gc_scratch_probe' in bypasses and 'gc_delivery_loan' in bypasses
laser_hash, checker_hash = Path('compiler-pair').read_text().splitlines()
assert all(re.fullmatch('[0-9a-f]{64}', value) for value in (laser_hash, checker_hash))
evidence = {
    'compiler_sha256': laser_hash, 'lean_checker_sha256': checker_hash,
    'crate': 'exact-game-core', 'group': 'world', 'entry': './check.sh',
    'compiler_pin': Path('compiler-pin').read_text().strip(),
    'exact3_pin': os.environ.get('EXACT3_PIN', 'fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f'),
    'host': {'system': platform.system(), 'release': platform.release(),
             'machine': platform.machine(), 'rust': Path('rust-version').read_text().strip()},
    'library_sha256': digest('joined.lsrk'),
    'rungs': {
        '3': {'files': ['game/core/src/world.rs', 'game/core/tests/boundary.rs', 'game/core/src/staged.rs', 'game/core/tests/staged.rs',
                        'game/core/src/resources.rs', 'game/core/src/scratch.rs', 'game/core/tests/scratch.rs',
                        'game/core/tests/scratch_boundaries.rs'],
              'scope': 'pose revision publication, rebuild and restore, pending pose break storage and drain, missing component diagnostics on the native host, factory order and keys, unpublished prefix and construction failure, tick projections, ordered capability search and boundary hooks, typed resource guard admission and release, saved game column lookup, ordinal checks and per-column duplicate admission through typed staging, listed resource slots, sealed and paged bindings, resource hash source, cache decisions, digest and byte charges, retained identity comparison and presence labels, capture seals, ordered restore writes, resource presence, canonical tag, first write, detach and failed clone retries, stamp publication and delayed release, scratch metadata sizing, recursive borrow diagnostics, epochs and exhaustion, ticket admission and release, clear policy, proof history scheduling, first mismatch, release order and key order',
              'host': 'typed probes and downcasts, hook bodies, RefCell backing, registered typed storage and row decoders, paged hash callbacks, encoding, cache cells, reference counts, pinning, clone, destruction and store clock, typed payloads, opaque type tokens, callback code, counter sink, unwinding and execution of the requested simulation operations',
              'adapter_bypasses_refused': bypasses,
              'public_replays': {'resources': 6, 'capabilities': 4, 'differences': 1},
              'commands': ['bash ../oracle/adapter/test.sh $out', 'bash oracle/resources/adapter.sh $out',
                           'cargo test --offline --locked -p exact-game-core',
                           'cargo test --offline --locked -p exact-game-drift'],
              'core': integrated('exact-game-core'), 'dependent': integrated('exact-game-drift')},
        '1': {'native64': lean('native64'), 'wasm32': lean('wasm32'),
              'commands': ['laser verify joined.lsrk --lean --target={native64,wasm32} --json',
                           'laser build joined.lsrk --lean --release --target=native64 --emit-abi combined --static-lib libjoined.a',
                           'laser build joined.lsrk --lean --release --target=wasm32 -o joined.wasm']},
        '2': {'files': ['game/core/src/world.rs', 'game/core/src/staged.rs', 'game/core/tests/staged.rs', 'game/core/tests/boundary.rs', 'game/core/tests/lending.rs', 'game/core/src/scratch.rs', 'game/core/src/resources.rs', 'game/core/examples/dense_digest.rs', 'game/core/tests/dense/twins.rs', 'game/core/tests/cow_paging_020.rs', 'game/core/tests/dense.rs', 'game/core/tests/miri.rs', 'game/core/tests/scratch.rs', 'game/core/tests/scratch_boundaries.rs'],
              'scope': 'empty bundles, Transform, fixed scalar and String staging, retained String resources, direct edits, required reads and writes, guards, first-write marks and queries, saved column selection, leaf removal, breaks, scratch loans, proof scheduling, Example and Delay scratch callbacks and their simulation hashes, retained resize and caught clear or callback failures, Counter resource transactions, hash dispatch, registered slot bindings and lookup, resource write stamps, release order, capture seals and ordered restore, clock, capability boundaries and ordered type searches, Value lending, a copy-on-write Hot column, EntityMap resource round trip and generation pruning, Anchor guard conflicts and page refusals, checkpoint and fork Body rows, Reach updates and initial Looks publication, Loose and Fragile page ownership, small PagedMap forks, u64 row updates, set and poison windows, ordinary and run traversal, current and previous Shown values, Summing and Twins traversal order, WorldPose fallback and parentless counters, and the dense digest example',
              'partial': ['game/core/src/world.rs', 'game/core/src/staged.rs', 'game/core/src/scratch.rs', 'game/core/src/resources.rs'],
              'callback_events': callback_events, 'callback_sha256': digest('callbacks.bin'),
              'callback_rust': {'passed': 9, 'ignored': 1},
              'construction': construction, 'construction_sha256': digest('construct/construct.bin'),
              'capability_errors_sha256': digest('capabilities/capability_reasons.txt'),
              'capabilities': capabilities, 'capabilities_vectors_sha256': digest('capabilities/capabilities.bin'),
              'retained_comparisons': diff_count, 'difference_vectors_sha256': digest('difference/differences.bin'),
              'transform_operations': transform_rows, 'transform_sha256': digest('transform/transform.bin'),
              'fallback_rows': fallback_rows, 'fallback_sha256': digest('fallback/fallback.bin'),
              'fallback_costs': fallback_costs, 'fallback_costs_sha256': digest('fallback/cost.bin'),
              'guarded_transforms': change_rows, 'changes_sha256': digest('transform_guard/changes.bin'),
              'drift_checkpoint': {'bytes': len(narrow), 'sha256': digest('drift/narrow.save'),
                                   'hash_pairs': 12, 'hashes_sha256': digest('drift/hashes.txt'),
                                   'compact_bytes': 3551, 'compact_sha256': digest('drift/compact.save'),
                                   'restored_ticks': [2,3],
                                   'mutations_wasm': len(frame_edits)},
              'drift_derived': {'distances': drift_rows, 'reach_sha256': digest('drift/reach.bin'),
                                'breaks': 150, 'first_frame_sha256': digest('drift/published.bin'),
                                'mutations_wasm': len(derived_edits)},
              'drift_bodies': drift_rows, 'drift_seeded': 150, 'drift_sha256': digest('drift/drift.bin'),
              'notes_frame': {'hashes': len(notes_hashes), 'bytes': notes_size, 'sha256': digest('notes/notes.save')},
              'map_snapshots': wide_rows, 'map_traces_sha256': digest('entities/ergonomics.txt'),
              'entities': entities, 'entities_vectors_sha256': digest('entities/entities.bin'),
              'proof': proof, 'computed_scratch_hashes': sum(proof[k] for k in ('kept', 'loaded', 'opened')),
              'proof_vectors_sha256': digest('proof.bin'),
              'stage_frames': {'hashes': len(stage_rows), 'frames': stage_count, 'bytes': stage_bytes,
                               'sha256': digest('stage_frames_check/stage.bin')},
              'scratch_edges': {'events': len(edge_rows), 'frames': len(edge_frames),
                                'sha256': digest('scratch_edges/edges.bin')},
              'scratch_restore': {'save_bytes': history_bytes, 'hashes': len(history_rows)*3,
                                  'sha256': digest('scratch_restore/example.bin')},
              'owned': owned, 'owned_vectors_sha256': digest('owned/owned.bin'),
              'directory': directory, 'directory_vectors_sha256': digest('directory.bin'),
              'guard_owner': {'rows': resources['seeded_resource_transactions'],
                              'mutations': len(guard_owner_edits),
                              'wasm_bytes': Path('guard_owner/driver.wasm').stat().st_size,
                              'sha256': digest('guard_owner/trace.bin')},
              'list_owner': {'lookups': directory['lookup'], 'mutations': len(list_edits),
                             'wasm_bytes': Path('list_owner/driver.wasm').stat().st_size,
                             'sha256': digest('list_owner/directory.bin')},
              'writes': writes, 'write_vectors_sha256': digest('writes.bin'),
              'restore': restores, 'restore_vectors_sha256': digest('restore.bin'),
              'hash_actions': hash_actions, 'hash_vectors_sha256': digest('hash.bin'),
              'string_resources': {'transactions': string_runs, 'sample': string_sample,
                                   'sha256': digest('string_resources/resources.bin'), 'mutations': len(string_edits)},
              'text_rows': {'attempts': text_events, 'bytes': text_size, 'sha256': digest('text_rows/rows.bin'),
                            'generated': text_counts, 'mutations_native': len(text_edits)},
              'fixed_rows': {'attempts': fixed_events, 'bytes': fixed_size, 'sha256': digest('fixed_rows/rows.bin'),
                             'generated': fixed_counts, 'mutations_native': len(fixed_edits)},
              'column_events': column_events, 'column_sha256': digest('columns.bin'),
              'column_owner': {'rows': column_events, 'mutations': len(column_owner_edits),
                               'wasm_bytes': Path('column_owner/driver.wasm').stat().st_size,
                               'sha256': digest('column_owner/columns.bin')},
              'map_events': map_events, 'map_sha256': digest('maps/maps.bin'),
              'map_mutations_wasm': len(map_edits), 'anchor_hashes': {'pairs': 4, 'sha256': digest(anchors), 'mutations_wasm': len(anchor_edits)},
              'page_refusals': {'cases': 2, 'sha256': digest('page_reason/pages.bin'),
                                'mutations_native': len(page_edits)},
              'guard_events': guard_events, 'guard_sha256': digest('guards/guards.bin'),
              'copy': cow, 'copy_sha256': digest('cow/cow.bin'),
              'order': order, 'order_vectors_sha256': digest('order/trace.bin'),
              'dense': dense, 'dense_sha256': digest('dense/dense.txt'),
              'dense_mutations_wasm': len(dense_edits),
              'ordinary': {'three_arm': ordinary_small, 'ticks': 1912, 'digests': 6,
                           'shown_per_form': 9092, 'shown_sha256': shown_sha, 'watch_cases': 4,
                           'mutations_wasm': len(ordinary_edits),
                           'buffer_sha256': digest(root.parent/'shared/look_buffer.lsrk'),
                           'native_refused': ['skip', 'replace']},
              'dense_reloads': {'resumed_hashes': reload_hashes, 'files': len(saves),
                                'mutations_wasm': len(load_edits), 'generated': generated_loads},
              'dense_saves': {'files': len(saves), 'bytes': save_bytes, 'mutations_wasm': len(wire_edits)},
              'dense_checkpoints': {'steps': checkpoint_steps, 'mutations_wasm': len(checkpoint_edits),
                                    'cases': Path('checkpoints/cases.txt').read_text().splitlines()},
              'dense_readers': {'layouts': [1, 12, 513, 1600], 'three_arm': [1, 12], 'frames': 160,
                                'rejections': 2, 'sha256': digest('readers/readers.txt'), 'mutations_wasm': len(reader_edits)},
              'permuted': {'visits': permuted_visits, 'ticks': 48, 'seeds': [29,1,2,3,4,5],
                           'sha256': digest('permuted/visits.txt'), 'mutations_wasm': len(permuted_edits)},
              'dense_interrupt': {'layouts': [12, 1600], 'three_arm': [12], 'watch_sha256': digest('interrupt/watch.txt'),
                                  'panic_bytes': len(panic_reasons[0]), 'panic_sha256': digest('interrupt/panic.txt'), 'mutations_wasm': len(interrupt_edits)},
              'scratch_events': loan_events, 'scratch_vectors_sha256': digest('loans.bin'),
              'scratch_owner': {'rows': loan_events, 'mutations': len(loan_owner_edits),
                                'wasm_bytes': Path('scratch_owner/driver.wasm').stat().st_size,
                                'sha256': digest('scratch_owner/trace.bin')},
              'scratch_rust': {'passed': 10, 'ignored': 1},
              'seals': {'rows': len(seal_rows), 'mutations': len(seal_edits), 'kinds': seal_kinds,
                        'sha256': digest('seals/requests.bin')},
              'cells': {'rows': len(cell_rows), 'mutations': len(cell_edits), 'operations': cell_events,
                        'absent': absences, 'sha256': digest('cells/requests.bin')},
              'cell_owner': {'rows': len(cell_rows), 'mutations': len(cell_owner_edits),
                             'wasm_bytes': Path('cells/owner/driver.wasm').stat().st_size,
                             'sha256': digest('cells/owner/requests.bin')},
              'clone_failure': {'rows': len(clone_rows), 'mutations': len(clone_edits),
                                'retries': clone_retries, 'sha256': digest('clone_failure/requests.bin')},
              'epochs': {'rows': len(epoch_rows), 'mutations': len(epoch_edits),
                         'failures': epoch_failures, 'sha256': digest('epochs/requests.bin')},
              'stage_owner': {'rows': len(key_rows), 'mutations': len(stage_owner_edits),
                              'wasm_bytes': Path('staging_keys/owner/driver.wasm').stat().st_size,
                              'sha256': digest('staging_keys/owner/requests.bin')},
              'staging_keys': {'rows': len(key_rows), 'mutations': len(key_edits),
                               'duplicates': duplicates, 'sha256': digest('staging_keys/requests.bin')},
              'propagation': {'rows': len(pose_rows), 'mutations': len(pose_edits),
                              'sha256': digest('propagation/requests.bin')},
              'ordinals': {'rows': len(ordinal_rows), 'accepted': ordinal_kinds.count('-'),
                           'borrowed': ordinal_kinds.count('b'), 'owned': ordinal_kinds.count('s'),
                           'sha256': digest('ordinals/requests.bin'), 'mutations': len(ordinal_edits)},
              'break_owner': {'rows': sum(drains), 'mutations': len(page_owner_edits),
                              'wasm_bytes': Path('break_pages/owner/driver.wasm').stat().st_size,
                              'sha256': digest('break_pages/owner/requests.bin')},
              'break_pages': {'rows': sum(drains), 'mutations': len(paged_edits), 'drains': drains,
                              'sha256': digest('break_pages/requests.bin')},
              'pending_breaks': {'rows': len(break_rows), 'frames': 6, 'published': 33,
                                 'sha256': digest('pending_breaks/requests.bin'), 'mutations': len(break_edits)},
              'missing_reasons': len(missing), 'missing_sha256': digest('missing/reasons.bin'),
              'resource_refusals': len(reasons), 'resource_refusals_sha256': digest('resource_text/reasons.bin'),
              'emission_requests': {'operations': len(emissions), 'messages': int(counts[1]),
                                    'cues': int(counts[2]), 'mutations': len(emission_edits)},
              'scratch_attribution': {'tick': int(tick), 'types': used.split(','),
                                      'diagnostic': rendered, 'sha256': digest('attribution/fault.bin'),
                                      'ignored_test': 'a_failed_proof_names_only_scratch_whose_reset_changes_the_hash',
                                      'explicit_rust_failures': 1, 'assertion_expected': [leak_name]},
              'scratch_diagnostics': {'nested': len(busy.splitlines()), 'nested_bytes': busy_size,
                                      'nested_sha256': digest('diagnostics/busy.bin'),
                                      'scalars': scalar_count, 'trace_bytes': message_size,
                                      'mutations': len(message_edits)},
              'scratch_type_requests': sum(t['events'].get('take', 0) for t in loans.values()),
              'scratch_traces': loans, 'staging_events': sum(sum(row.values()) for row in traces.values()),
              'resource_events': resources, 'resource_vectors_sha256': digest('resources.bin'),
              'lending_traversals': lending, 'lending_vectors_sha256': digest('lending.bin'),
              'events_per_arm': len(paged_rows) + len(seal_rows) + len(cell_rows) + len(clone_rows) + len(epoch_rows) + len(key_rows) + len(pose_rows) + len(ordinal_rows) + len(break_rows) + len(busy.splitlines()) + len(stage_rows) + stage_count + len(edge_rows) + len(history_rows) + 1 + len(missing) + len(reasons) + len(emissions) + change_rows + fallback_rows + fallback_costs + transform_rows + 2 * drift_rows + 150 + 1 + 12 + 2 + 2 + diff_count + wide_rows + len(notes_hashes) + 1 + construction['opens'] + construction['calls'] + capabilities['searches'] + sum(entities.values()) + sum(proof.values()) + sum(owned.values()) + directory['binding'] + directory['lookup'] + sum(writes.values()) + column_events + fixed_events + text_events + sum(string_runs['counts']) + map_events + restores['capture'] + restores['restore'] + sum(hash_actions.values()) + order['ticks'] + 8 + callback_events + guard_events + 2 + 4 + 2 + cow['snapshots'] + sum(dense['three_arm'].values()) + sum(ordinary_small.values()) + ordinary_small['shown_per_form'] + sum(lending.values()) + sum(resources.values()) + loan_events + sum(sum(row.values()) for row in traces.values()),
              'staging_cases': len(traces)-1, 'boundary_cases': 3, 'lending_cases': 3, 'seeded_worlds': traces['seeded']['0'],
              'generated_native_staging': generated_rows,
              'counts_by_operation': traces, 'vectors_sha256': digest('staging.bin'),
              'arms': ['native-O3', 'ASan/UBSan with forced checks', 'Pilot', 'wasm32'],
              'native_tests': sum(native_tests.values()), 'native_tests_by_suite': native_tests,
              'mutations_rejected': len(mutations),
              'mutations_survived': 0, 'rejected': mutations,
              'commands': ['bash oracle/record.sh $out', 'bash oracle/generated/check.sh $out', 'bash oracle/dense/check.sh $out', 'bash oracle/interrupt/check.sh $out', 'bash oracle/permuted/check.sh $out', 'bash oracle/readers/check.sh $out', 'bash oracle/checkpoints/check.sh $out',
                           'bash oracle/callbacks/record.sh $out', 'python3 oracle/callbacks/vectors.py',
                           'laser test callback_tests.lsrk --target=native64',
                           'laser build callbacks.lsrk --lean --release --target=wasm32 -o callbacks.wasm',
                           'python3 oracle/mutate.py callbacks', 'bash oracle/anchors/check.sh $out',
                           'laser test anchor_tests.lsrk --target=native64',
                           'laser build driver.lsrk --lean --release --target=wasm32 -o driver.wasm (anchors)',
                           'python3 oracle/anchors/mutate.py', 'bash oracle/guards/check.sh $out', 'laser test guard-tests.lsrk --target=native64',
                           'node oracle/guards/wasm.mjs', 'python3 oracle/guards/mutate.py',
                           'bash oracle/page_reason/check.sh $out',
                           'bash oracle/columns/check.sh $out', 'bash oracle/fixed_rows/check.sh $out', 'bash oracle/text_rows/check.sh $out', 'bash oracle/string_resources/check.sh $out', 'laser test columns_test.lsrk --target=native64',
                           'laser build columns_driver.lsrk --lean --release --target=wasm32 -o columns.wasm',
                           'python3 oracle/mutate.py columns', 'bash oracle/maps/check.sh $out', 'laser test map_tests.lsrk --target=native64',
                           'laser build map_driver.lsrk --lean --release --target=wasm32 -o maps.wasm',
                           'node oracle/maps/wasm.mjs', 'python3 oracle/maps/mutate.py',
                           'bash oracle/construct/check.sh $out', 'laser test construct_tests.lsrk --target=native64',
                           'laser build driver.lsrk --lean --release --target=wasm32 -o construct.wasm',
                           'python3 oracle/construct/mutate.py',
                           'bash oracle/capabilities/check.sh $out', 'laser test capabilities_test.lsrk --target=native64',
                           'laser build capabilities_driver.lsrk --lean --release --target=wasm32 -o capabilities.wasm',
                           'python3 oracle/mutate.py capabilities', 'bash oracle/difference/check.sh $out',
                           'laser test difference_tests.lsrk --target=native64',
                           'laser build difference_driver.lsrk --lean --release --target=wasm32 -o difference.wasm',
                           'python3 oracle/mutate.py difference',
                           'bash oracle/entities/check.sh $out', 'bash oracle/notes/check.sh $out', 'laser test entities_test.lsrk --target=native64',
                           'laser build entities_driver.lsrk --lean --release --target=wasm32 -o entities.wasm',
                           'python3 oracle/mutate.py entities', 'bash oracle/ergonomics/check.sh $out',
                           'laser test wide_tests.lsrk --target=native64',
                           'laser build wide_driver.lsrk --lean --release --target=wasm32 -o wide.wasm',
                           'node oracle/ergonomics/wasm.mjs', 'python3 oracle/ergonomics/mutate.py',
                           'bash oracle/proof/check.sh $out', 'laser test proof_test.lsrk --target=native64',
                           'laser build proof_driver.lsrk --lean --release --target=wasm32 -o proof.wasm',
                           'python3 oracle/mutate.py proof', 'laser test games_test.lsrk --target=native64',
                           'laser build games_driver.lsrk --lean --release --target=wasm32 -o games.wasm',
                           'python3 oracle/mutate.py games', 'bash oracle/scratch_restore/check.sh $out', 'bash oracle/scratch_edges/check.sh $out',
                           'bash oracle/stage_frames/check.sh $out',
                           'bash oracle/transform/check.sh $out', 'laser test transform_tests.lsrk --target=native64',
                           'laser build transform_driver.lsrk --lean --release --target=wasm32 -o transform.wasm',
                           'node oracle/transform/wasm.mjs', 'python3 oracle/mutate.py transform',
                           'bash oracle/fallback/check.sh $out', 'laser test fallback_tests.lsrk --target=native64',
                           'laser test cost_tests.lsrk --target=native64',
                           'laser build {fallback,cost}_driver.lsrk --lean --release --target=wasm32',
                           'node oracle/fallback/wasm.mjs {fallback,cost}', 'python3 oracle/fallback/mutate.py',
                           'bash oracle/transform_guard/check.sh $out', 'laser test changes_tests.lsrk --target=native64',
                           'laser build changes_driver.lsrk --lean --release --target=wasm32 -o changes.wasm',
                           'node oracle/transform_guard/wasm.mjs', 'python3 oracle/mutate.py transform_guard',
                           'bash oracle/drift/check.sh $out', 'bash oracle/drift/frame.sh $out',
                           'laser test narrow_tests.lsrk --target=native64',
                           'laser build frame_driver.lsrk --lean --release --target=wasm32 -o frame.wasm',
                           'node oracle/drift/frame.mjs', 'node oracle/drift/wide.mjs',
                           'python3 oracle/drift/frame_mutate.py', 'laser test drift_test.lsrk --target=native64',
                           'laser build drift_driver.lsrk --lean --release --target=wasm32 -o drift.wasm',
                           'node oracle/drift/wasm.mjs', 'node oracle/drift/published.mjs', 'python3 oracle/drift/derived_mutate.py', 'python3 oracle/drift/mutate.py',
                           'bash oracle/owned/check.sh $out', 'laser test owned_test.lsrk --target=native64',
                           'laser build owned_driver.lsrk --lean --release --target=wasm32 -o owned.wasm',
                           'node oracle/owned/wasm.mjs', 'python3 oracle/mutate.py owned',
                           'bash oracle/directory/check.sh $out', 'laser test directory_test.lsrk --target=native64',
                           'laser build directory_driver.lsrk --lean --release --target=wasm32 -o directory.wasm',
                           'python3 oracle/mutate.py directory',
                           'bash oracle/writes/check.sh $out', 'laser test writes_test.lsrk --target=native64',
                           'laser build writes_driver.lsrk --lean --release --target=wasm32 -o writes.wasm',
                           'python3 oracle/mutate.py writes',
                           'bash oracle/restore/check.sh $out', 'laser test restore_test.lsrk --target=native64',
                           'laser build restore_driver.lsrk --lean --release --target=wasm32 -o restore.wasm',
                           'python3 oracle/mutate.py restore', 'bash oracle/hash/check.sh $out', 'laser test hash_test.lsrk --target=native64',
                           'laser build hash_driver.lsrk --lean --release --target=wasm32 -o hash.wasm',
                           'python3 oracle/hash/mutate.py', 'bash oracle/order/check.sh $out', 'bash oracle/diagnostics/check.sh $out', 'bash oracle/attribution/check.sh $out', 'bash oracle/emission/check.sh $out', 'bash oracle/resource_text/check.sh $out', 'bash oracle/missing/check.sh $out', 'bash oracle/pending_breaks/check.sh $out', 'bash oracle/break_pages/check.sh $out', 'bash oracle/ordinals/check.sh $out', 'bash oracle/propagation/check.sh $out', 'bash oracle/staging_keys/check.sh $out', 'bash oracle/epochs/check.sh $out', 'bash oracle/clone_failure/check.sh $out', 'bash oracle/cells/check.sh $out', 'bash oracle/seals/check.sh $out', 'laser test tests.lsrk --target=native64 (order)',
                           'node oracle/order/wasm.mjs', 'python3 oracle/order/mutate.py',
                           'bash oracle/cow/check.sh $out', 'laser test tests.lsrk --target=native64 (cow)',
                           'laser test large.lsrk --target=native64 (cow)',
                           './native', 'node oracle/cow/wasm.mjs', 'python3 oracle/cow/mutate.py',
                           'laser test dense_tests.lsrk --target=native64',
                           './run-dense', 'node oracle/dense/wasm.mjs', 'bash oracle/ordinary/check.sh $out', 'python3 oracle/dense/mutate.py', 'bash oracle/scratch/record.sh $out',
                           'python3 oracle/scratch/vectors.py', 'bash oracle/resources/record.sh $out',
                           'python3 oracle/resources/assemble.py', 'laser test res_tests.lsrk --target=native64',
                           'python3 oracle/resources/mutate.py', 'bash oracle/lending/record.sh $out',
                           'python3 oracle/lending/assemble.py', 'laser test lend_tests.lsrk --target=native64',
                           'python3 oracle/lending/mutate.py', 'python3 oracle/assemble.py',
                           'laser test tests.lsrk --target=native64', 'python3 oracle/mutate.py',
                           'laser build driver.lsrk --lean --release --target=wasm32 -o driver.wasm',
                           'laser build res_driver.lsrk --lean --release --target=wasm32 -o res_driver.wasm',
                           'laser build lend_driver.lsrk --lean --release --target=wasm32 -o lend_driver.wasm',
                           'node oracle/wasm.mjs']},
    },
}
(root / 'evidence.json').write_text(json.dumps(evidence, indent=2, sort_keys=True) + '\n')
print('Recorded', evidence['rungs']['2']['events_per_arm'], 'events and', len(mutations), 'rejected mutations')
