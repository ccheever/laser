"""Log inputs at entry only. Measure outputs separately with unchanged Rust."""
from pathlib import Path
import os
from collections import Counter


def capture(root, workspace, run):
    package = workspace(root)
    debt = package/"src/debt.rs"
    src = debt.read_text()
    # No instrumentation is used to derive a result or verdict.
    for method, note in {
        'admit': '''fh_note("admit", &[self.bytes,self.entries,held_records,held_entries,held_extent,
                       options.replay_bytes,options.replay_entries,options.backpressure_bytes,durability as u64]);''',
        'committed': '''self.fh_note(3,Some(request),false,[owes as u64,near as u64,flush_records.unwrap_or(0),
                        rewrite_calls,list_full as u64,replay_room]);''',
        'refused': 'self.fh_note(2,Some(request),false,[0;6]);',
        'sliced': 'self.fh_note(4,None,more,[read_split as u64,0,0,0,0,0]);',
        'wait_for_extent': 'self.fh_note(1,Some(request),waits,[0;6]);',
        'jump': 'self.fh_note(5,None,bulk_waits,[0;6]);',
    }.items():
        start = src.index('pub fn '+method+'(')
        pos = src.index('{', start) + 1
        src = src[:pos]+'\n        '+note+src[pos:]
    debt.write_text(src+'\n'+Path('oracle/observe.rs').read_text())
    trace = root/'calls.txt'
    trace.unlink(missing_ok=True)
    os.environ["FH_TRACE"] = str(trace)
    log = run("rung2", "cargo", "test", "--offline", "--locked", "--release",
              "-p", "exact-store-file-host", "--lib", "service_tests::", "--",
              "--include-ignored", "--test-threads=1", cwd=root)
    assert "5 passed; 0 failed; 0 ignored" in log, log
    rows = [line.split(' ', 1) for line in trace.read_text().splitlines()]
    counts = Counter(case for case,_ in rows)
    assert len(counts) == 5
    distinct = sorted(set(row for _,row in rows))
    return dict(counts), distinct
