"""Replay independent K entry points with their own exact set of sources."""
from pathlib import Path

from records import joined_fragment


def edit_fixture():
    from run import generate
    folder = Path('index/oracle')
    raw = (folder/'vectors.csv').read_text()
    raw = ''.join(row for row in raw.splitlines(True) if row.startswith('idxedits,'))
    tests, counts = generate(raw)
    replay = (folder/'replay.lsrk').read_text()
    replay = replay[replay.index('fn gs_replay_idxedits('):].split('\nfn ', 1)[0]
    return (joined_fragment(Path('types.lsrk'))+'\n'+Path('index/edits.lsrk').read_text()
            +'\n'+replay+'\n'+tests['idxedits'])


def environment():
    from faults import sha, fixtures, pin
    files = ['index/edits.lsrk', 'types.lsrk', 'shared/groups/fields.lsrk',
             'index/oracle/observe.rs', 'index/oracle/vectors.csv', 'index/oracle/replay.lsrk',
             'index/oracle/sources.txt', 'oracle/isolate.py', 'oracle/fast.py',
             'oracle/local.py', 'oracle/wasm.js', 'oracle/test_report.py',
             'oracle/mutation.py', 'oracle/records.py']
    files += ['index/'+f for f in Path('index/oracle/sources.txt').read_text().splitlines()]
    import hashlib
    return dict(compiler_pin=pin(), vendors=fixtures(), inputs={p:sha(Path(p)) for p in files},
                vector_program_sha256=hashlib.sha256(edit_fixture().encode()).hexdigest())
