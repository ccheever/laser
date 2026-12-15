"""Check the inventory and replay claims against this invocation's traces."""
import csv
import re
from pathlib import Path


def inventory(root, tree, runtime):
    crate = root/'game/scene-text'
    files = {str(p.relative_to(root)) for part in ('src', 'tests')
             for p in (crate/part).rglob('*.rs')}
    with open('coverage.csv', newline='') as table:
        rows = list(csv.DictReader(table))
    assert len(files) == len(rows) and files == {r['rust_path'] for r in rows}
    lines = 0
    cases_by_file = {}
    for row in rows:
        path = row['rust_path']
        data = (root/path).read_bytes()
        assert data.count(b'\n') == int(row['rust_lines']), path
        lines += data.count(b'\n')
        for name in row['k_paths'].split():
            assert Path(name).is_file(), name
        if row['kind'] == 'test':
            assert row['status'] in ('untouched', 'partial', 'replayed'), path
        elif not path.endswith('/command_defaults.rs'):
            continue
        assert (tree/path).read_bytes() == data, path
        suite = 'exact_game_scene_text' if '/src/' in path else Path(path).stem
        names = set(re.findall(r'#\[test\](?:\s*#\[.*?\])*\s*fn (\w+)', data.decode()))
        hits = {name.split('::')[-1] for name in runtime['reached'].get(suite, [])}
        hits.update(k.split('/')[-1] for k in runtime['isolated'] if k.startswith(suite+'/'))
        hits.update(runtime['separate_release_measurements']['reached'].get(suite, []))
        if names:
            traced = len(names & hits)
            cases_by_file[path] = dict(traced=traced, total=len(names), missing=sorted(names-hits))
            assert (row['status'] == 'replayed') == (traced == len(names)), path
            assert (row['rung'] == '3') == bool(traced), path
            if row['status'] in ('replayed', 'partial') and row['kind'] == 'test':
                assert row['notes'].startswith(f'{traced} of {len(names)} cases traced'), path
        else:
            assert path.endswith('/common/mod.rs'), path
    return dict(files=len(rows), lines=lines, cases=cases_by_file)
