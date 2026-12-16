"""Observe calls in the real linked tests separately from the Rust capture."""
from collections import Counter
from pathlib import Path
import os
import shutil


def instrument(bridge):
    source=bridge.replace('pub fn emit(', '#[track_caller]\npub fn emit(',1)
    marker='\n    answer\n}'
    assert source.count(marker)==1
    source=source.replace(marker,'\n    completed(op);'+marker)
    return source+'\n'+Path('oracle/adapter/live_calls.rs').read_text()


def restore_bodies(tree):
    original=Path(os.environ['RUST_TREE'])/'web/src'
    for name in ('view-arms.rs','component_factories.rs'):
        path=tree/'web/src'/name
        shutil.copyfile(original/name,path)
        assert path.read_bytes()==(original/name).read_bytes()


def observed(path):
    counts=Counter(path.read_bytes())
    # The assigned cases exercise curried actions, declarations, uses,
    # slot facts, scope queries and the two view-arm stages. A CSS printer
    # requires a numeric property and is checked by the separate style rows.
    required={10,11,21,22,23,24,26,27,28}
    return dict(completed={str(op):counts[op] for op in (10,11,*range(20,29))},
                value_projections=counts[71],
                shape_calls={str(op):counts[op] for op in range(66,71)},
                missing=sorted(required-set(counts)))


def check_link(results,full=False):
    runtime=results['0']['runtime']
    # All eleven owners' operations run in the full suite. The focused
    # apps reach the numeric-style predicate but no numeric CSS output.
    return (all(runtime['shape_calls'].values()) and not runtime['missing'] and runtime['completed']['25']>0
            and (not full or runtime['completed']['20']>0))


def control(work,run,suites):
    jobs=suites(work,False,run,fault=True)
    assert all(row['exit']==0 and row.get('passed')==count
               for row,count in zip(jobs.values(),[9,8])) and len(jobs)==2,jobs
    assert not check_link(jobs) and not any(jobs['0']['runtime']['completed'].values()),jobs
    return dict(unchanged_rust_bodies=['view-arms.rs','component_factories.rs'],
                rejected=True,jobs=jobs)
