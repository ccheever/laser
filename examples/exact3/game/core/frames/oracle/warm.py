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


def harvest(game,commands):
    logs=[]
    for spec in (['--lib','present::instance_edit_tests::'],['--test','present_cost']):
        args=['cargo','test','--offline','--locked','-p','exact-game-core',*spec,'--','--nocapture','--test-threads=1']
        commands.append('CARGO_PROFILE_DEV_DEBUG=0 '+' '.join(args))
        env=dict(os.environ,CARGO_PROFILE_DEV_DEBUG='0')
        check=sp.run(args,cwd=game,env=env,stdout=sp.PIPE,stderr=sp.STDOUT,text=True)
        Path(spec[-1].strip(':').replace('::','_')+'.log').write_text(check.stdout)
        check.check_returncode()
        logs.append(check.stdout)
    actual=vectors(*logs)
    assert actual==(here/'warm.txt').read_text(),actual


def body(home,core):
    parts=[(core/p).read_text() for p in ['types.lsrk','vendor/game/data/text.lsrk',
        'looks/decisions.lsrk','looks/rows.lsrk','looks/transaction.lsrk']]
    parts.extend([(home/'warm.lsrk').read_text(),(here/'warm.lsrk').read_text()])
    for i,line in enumerate((here/'warm.txt').read_text().splitlines()):
        kind,n,changed,writes,probes=line.split()
        instance='false' if kind=='entity' else 'true'
        warm='true' if kind=='entity' else 'false'
        parts.extend([f'pub fn test_gc_frames_retained_{i}() -> bool:',
            f'\treturn gc_frames_warm_cases(rows_n: {n}, changed: {changed}, writes: {writes}, probes: {probes}, instance: {instance}, warm: {warm})'])
    return '\n'.join(parts)+'\n'
