"""Separate the portable vector claims from full native integration."""
import csv
import gzip
import hashlib
import json
import os
from pathlib import Path

from concurrent.futures import ThreadPoolExecutor
from adapter import providers
import integration
import observe
from replay import steps

HERE = Path(__file__).resolve().parent


def measure(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def counts(table):
    total = {}
    for row in table.values():
        for key,value in row.items():
            if key!='sha256':
                total[key] = total.get(key,0)+value
    return total


def portable(suite,evidence):
    import paging
    suite('pages',paging.suite(HERE.parents[1]),[('allow_self','if target<=pc:', 'if target<pc:')])
    tsv = (HERE/'steps.tsv').read_text()
    source,n = steps(tsv)
    evidence['lowering'] = dict(distinct=len(tsv.splitlines()),instructions=n)
    suite('steps',source,[
        ('inside_operand','lo==n or (steps[lo*2]>>32)!=target','lo==n'),
        ('wrong_pc','var head=(as_u64(pc)<<32)','var head=(as_u64(pc+1)<<32)'),
        ('lost_operand','steps[n*2+1]=operand','steps[n*2+1]=0'),
        ('jump_origin','steps[i*2+1]=as_u64(lo)','steps[i*2+1]=target'),
    ])


def build(work,run,laser):
    providers.libraries(work,run,laser)
    providers.catalogue(work,run,laser)


def compare(work,rust,target,run,clean,evidence):
    stock = integration.test_env(os.environ)
    rows = evidence['rungs']['3']
    other = evidence['rungs']['2']
    linked,env = providers.install(work,rust,target)
    providers.install_catalogue(work,rust,linked,env,run)
    env = integration.test_env(env)
    with (HERE.parent/'coverage.csv').open() as stream:
        ledger = list(csv.DictReader(stream))
    files = [row['rust_path'] for row in ledger]
    assert len(files)==len(set(files))==7
    physical = {name:(rust/name).read_bytes().count(b'\n') for name in files}
    for row in ledger:
        assert row['kind']=='test' and row['status']=='replayed'
        assert int(row['rust_lines'])==physical[row['rust_path']]
        assert row['rung']=='1', 'only the selected projections have portable differentials'
    evidence['test_lines'] = physical
    evidence['unmodified_tests'] = {f:measure(rust/f) for f in files}
    for name,digest in evidence['unmodified_tests'].items():
        assert measure(linked/name)==digest, name
    # Two independent Cargo targets, each limited to the configured jobs.
    left, right = [], []
    try:
        with ThreadPoolExecutor(2) as pool:
            a = pool.submit(integration.full,work,rust,rust,stock,'stock',left,clean)
            b = pool.submit(integration.full,work,rust,linked,env,'linked',right,clean)
            reference,actual = a.result(),b.result()
    finally:
        rows.extend(left+right)
    before,after = left[0],right[0]
    after['same_results'] = actual==reference
    after['same_census'] = ('census_sha256' in before and
                            before['census_sha256']==after.get('census_sha256'))
    after['extra_failures'] = sorted(set(after['failures'])-set(before['failures']))
    after['missing_failures'] = sorted(set(before['failures'])-set(after['failures']))
    original = observe.capture(run,work,rust,stock,'stock',other)
    replay = observe.capture(run,work,linked,env,'linked',other)
    differences = [k for k in original if original[k]!=replay.get(k)]
    evidence['native_observers'] = dict(cases=len(original), totals=counts(original),
                                        differences=differences)
    golden = json.loads((HERE/'cases.json').read_text())
    assert golden==original, [k for k in original if golden.get(k)!=original[k]]
    expected_steps = (HERE/'steps.tsv').read_bytes()
    for side in ['stock','linked']:
        assert expected_steps==(work/side/'steps.tsv').read_bytes(), side
    with gzip.open(HERE/'observations.gz') as expected, gzip.open(work/'stock/observations.gz') as a, \
            gzip.open(work/'linked/observations.gz') as b:
        while True:
            block = expected.read(65536)
            assert block==a.read(65536)==b.read(65536), differences
            if not block:
                break
    other.append(dict(command='compare native observation streams',compared=len(original),
                      mismatches=len(differences),counts=counts(original)))
    assert not differences
    integration.bypass(work,linked,env,rows,after)
    # ROLES is a build-time constant both in Rust and in the K catalogue.
    constants = {'tests::catalog_roles_match_scene_role_ordinals'}
    missing = set(after['unreached'])-constants
    if missing:
        raise ValueError('cases with no observed K return: '+str(sorted(missing)))
    if not after['same_results'] or not after['same_census']:
        raise ValueError('Cargo parity failed: '+str({k:after[k] for k in
            ('extra_failures','missing_failures','same_census')}))
