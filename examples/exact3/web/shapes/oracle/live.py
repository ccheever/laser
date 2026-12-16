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
    return source+'\n'+Path('oracle/adapter/live_calls.rs').read_text()+Path('oracle/adapter/answer.rs').read_text()


def track_reads(src):
    # Keep the wrapper up to indexing, comparison or iteration. Four
    # expressions return an owned String directly to their caller.
    for name in ('view-arms.rs','component_factories.rs'):
        p=src/name
        text=p.read_text().replace('crate::shapes_bridge::emit(', 'crate::shapes_bridge::observed_emit(')
        if name=='component_factories.rs':
            for args in ('20,&facts,&[css_name(id.unwrap()),&value]', '21, &args, &fields',
                         '22,&[idx,1,0,0,0],&[""]','24,&facts,&[]'):
                call=f'crate::shapes_bridge::observed_emit({args})'
                assert text.count(call)==1,call
                text=text.replace(call,call+'.into_string()')
        p.write_text(text)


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
                consumed={str(op):counts[128+op] for op in (10,11,*range(20,29))},
                value_projections=counts[71],
                list_calls=counts[74],list_reads=counts[202],
                piece_calls=counts[75],piece_reads=counts[203],
                index_calls=counts[73],index_reads=counts[201],
                shape_calls={str(op):counts[op] for op in range(66,71)},
                missing=sorted(required-set(counts)))


def check_link(results,full=False):
    pieces=[row['runtime'] for row in results.values()]
    if sum(r['piece_calls'] for r in pieces)==0 or any(r['piece_calls']!=r['piece_reads'] for r in pieces):
        return False
    runtime=results['0']['runtime']
    # All eleven owners' operations run in the full suite. The focused
    # apps reach the numeric-style predicate but no numeric CSS output.
    if not runtime['list_calls'] or runtime['list_calls']!=runtime['list_reads']:
        return False
    if not runtime['index_calls'] or runtime['index_calls']!=runtime['index_reads']:
        return False
    reads=runtime['consumed']
    if any(not int(n>0) <= reads[k] <= n for k,n in runtime['completed'].items()):
        return False
    return (all(runtime['shape_calls'].values()) and not runtime['missing'] and runtime['completed']['25']>0
            and (not full or runtime['completed']['20']>0))


def control(work,run,suites):
    jobs=suites(work,False,run,fault=True)
    assert all(row['exit']==0 and row.get('passed')==count
               for row,count in zip(jobs.values(),[9,8])) and len(jobs)==2,jobs
    assert not check_link(jobs) and not any(jobs['0']['runtime']['completed'].values()),jobs
    return dict(unchanged_rust_bodies=['view-arms.rs','component_factories.rs'],
                rejected=True,jobs=jobs)
