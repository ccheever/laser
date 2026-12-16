"""Harvest warm-work counts from the original Rust tests, including private counters."""
from pathlib import Path
import os
import re
import subprocess as sp

here=Path(__file__).resolve().parent


def vectors(instances,cost):
    for text in [instances,cost]:
        assert re.search(r'test result: ok\. [1-9]\d* passed; 0 failed;',text)
    # The two unseeded tests print the same work() observation.
    retained=sorted(set(tuple(map(int,x)) for x in re.findall(
        r'N=(\d+) seed=0: replayed=(\d+) lookups=(\d+) judgments=(\d+)',instances)))
    writes=sorted(tuple(map(int,x)) for x in re.findall(
        r'(\d+) staged, (\d+) changed, rewrite=false: (\d+) writes',instances))
    # Limit extraction to the unseeded cost() run. Allocation counts for
    # injected fresh vectors depend on Rust and are outside the projection.
    segment=cost.split('test changed_declarations_search_once_without_allocating ... ',1)[1].split('\nok',1)[0]
    single=sorted(tuple(map(int,x)) for x in re.findall(
        r'N=(\d+) changed=(\d+) allocations=(\d+) lookups=(\d+)',segment))
    probes=sorted(tuple(map(int,x)) for x in re.findall(
        r'lookup work N=(\d+) steps=(\d+) bound=\d+ seed=false',cost))
    assert retained and writes and single and probes
    assert [(n,p) for n,_,_,p in single]==probes
    lines=[]
    for n,replayed,steps,judgments in retained:
        assert replayed==judgments==0
        lines.append(f'instance {2*n} {n} {n} {steps}')
    for n,changed,written in writes:
        lines.append(f'writes {n} {changed} {written} {n}')
    for n,changed,allocated,steps in single:
        assert allocated==0
        lines.append(f'entity {n} {changed} {changed} {steps}')
    return '\n'.join(lines)+'\n'


def table_vectors(text):
    assert re.search(r'test result: ok\. 2 passed; 0 failed;',text)
    samples=re.findall(r'storage N=(\d+) seeded=(true|false) scope_bytes=\d+->\d+ pages=(\d+) reverse_live=(\d+) reverse_peak=(\d+) full_slots=(\d+)',text)
    assert len(samples)==4
    return ''.join(' '.join(t)+'\n' for t in sorted(samples))


def harvest(game,commands):
    logs=[]
    for spec in (['--lib','present::instance_edit_tests::'],['--test','present_cost'],['--lib','present::present_table::shrinking::']):
        args=['cargo','test','--offline','--locked','-p','exact-game-core',*spec,'--','--nocapture','--test-threads=1']
        commands.append('CARGO_PROFILE_DEV_DEBUG=0 '+' '.join(args))
        env=dict(os.environ,CARGO_PROFILE_DEV_DEBUG='0')
        check=sp.run(args,cwd=game,env=env,stdout=sp.PIPE,stderr=sp.STDOUT,text=True)
        Path(spec[-1].strip(':').replace('::','_')+'.log').write_text(check.stdout)
        check.check_returncode()
        logs.append(check.stdout)
    instances=instance_vectors(logs[0])
    assert instances==(here/'instances.txt').read_text()
    table=table_vectors(logs[2])
    assert table==(here/'table.txt').read_text(),table
    Path('table.txt').write_text(table)
    actual=vectors(*logs[:2])
    assert actual==(here/'warm.txt').read_text(),actual
    return instances


def body(home,core):
    parts=[(core/p).read_text() for p in ['types.lsrk','vendor/game/data/text.lsrk',
        'looks/decisions.lsrk','looks/rows.lsrk','looks/transaction.lsrk']]
    parts.extend([(home/'warm.lsrk').read_text(),(here/'warm.lsrk').read_text()])
    parts.insert(0,'from "look_buffer.lsrk" import GcLookPool, GcLookBuffer, gc_buffer_new, gc_buffer_find, gc_buffer_stage, gc_buffer_release')
    parts.append((here/'warm_full.lsrk').read_text())
    for i,line in enumerate((here/'warm.txt').read_text().splitlines()):
        kind,n,changed,writes,probes=line.split()
        instance='false' if kind=='entity' else 'true'
        warm='true' if kind=='entity' else 'false'
        parts.extend([f'pub fn test_gc_frames_retained_{i}() -> bool:',
            f'\treturn gc_frames_warm_cases(rows_n: {n}, changed: {changed}, writes: {writes}, probes: {probes}, instance: {instance}, warm: {warm})'])
    return '\n'.join(parts)+'\n'


def instance_vectors(text):
    """Keep exact work counts where observed and the law for band lookups."""
    assert 'arriving_instances_index_each_row_once ... ok' in text
    assert 'ordering_visits_no_key_of_a_scope_that_keeps_its_rows ... ok' in text
    lines=[]
    work=sorted(set(tuple(map(int,x)) for x in re.findall(
        r'N=(\d+) seed=(\d+): replayed=(\d+) lookups=(\d+) judgments=(\d+)',text)))
    assert {seed for _,seed,*_ in work}=={0,1,2}
    for n,seed,replayed,lookups,judgments in work:
        lines.append(f'retain {n} {n} {seed} {replayed} {judgments} {lookups} {n}')
    for rows,changed,rewrite,writes in re.findall(
            r'(\d+) staged, (\d+) changed, rewrite=(true|false): (\d+) writes',text):
        lines.append(f'retain {int(rows)//2} {changed} {3 if rewrite=="true" else 4} 0 0 {rows} {writes}')
    arrivals=re.findall(r'n=(\d+) repeat=(true|false) lookups=(\d+) bound=(\d+)',text)
    assert len(arrivals)==12
    for i,(n,repeat,steps,bound) in enumerate(arrivals):
        # The single-threaded test binary emits the N=N case, then growth
        # at 12 and 18 existing owners per arrival, in source order.
        ratio=[1,12,18][i//4]
        lines.append(f'arrive {n} {ratio} {repeat} {bound} {str(int(steps)>int(bound)).lower()}')
    return '\n'.join(lines)+'\n'
