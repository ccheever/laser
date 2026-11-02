#!/usr/bin/env python3
"""Real guarded cache trust runs; tiny oleans outside validator sources.
Usage (repo root): python3 showcase/checking/cache-trust.py [--tag PREFIX]
Default PREFIX has a UTC timestamp. Output: raw/ck1d/PREFIX-results.json and
PREFIX-*/. Each suite uses its own cache. No lake build, network, or validator
source writes. Intentional corruptions below never mint acceptance entries.
Healthy entries come exclusively from the real replay driver's addDeclCore path.
"""
import argparse
import datetime
import json
import os
from pathlib import Path
import sqlite3
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[2]
RAW = ROOT/'raw/ck1d'
DRIVER = ROOT/'showcase/checking/replay-cache'
BASE = '''prelude
import Init.Prelude
namespace ReplayTrust
def dep : Nat := VALUE
def mid : Nat := Nat.succ dep
def last : Nat := Nat.succ mid
theorem leaf : Eq last last := Eq.refl last
def label : String := "abc"
theorem label_eq : Eq label (String.ofList (List.cons (Char.ofNat 97) (List.cons (Char.ofNat 98) (List.cons (Char.ofNat 99) List.nil)))) := Eq.refl label
inductive Tree where
  | leaf : Nat → Tree
  | branch : Tree → Tree → Tree
end ReplayTrust
'''


class Suite:
    def __init__(self, prefix):
        self.prefix = prefix
        self.cache = RAW/(prefix+'-cache')

    def directory(self, tag):
        return RAW/(self.prefix+'-'+tag)

    def compile(self, tag, value, extra=''):
        directory = RAW/(self.prefix+'-fixtures')/tag
        directory.mkdir(parents=True, exist_ok=True)
        source = directory/'CacheTrust.lean'
        source.write_text(BASE.replace('VALUE', str(value))+extra)
        command = [sys.executable, str(ROOT.parent/'_orch/lean-guard.py'),
                   str(RAW/f'{self.prefix}-compile-{tag}.log'), 'lake', 'env', 'lean',
                   '--root='+str(directory), '-o', str(directory/'CacheTrust.olean'), str(source)]
        env = {**os.environ, 'LAKE_JOBS': '1', 'LEAN_NUM_THREADS': '1', 'LEAN_GUARD_GB': '90'}
        env.pop('LEAN_GUARD_JOBS', None)
        subprocess.run(command, cwd=ROOT/'validator', env=env, check=True)
        return directory

    def run(self, tag, fixture, *args, expect=True):
        fulltag = self.prefix+'-'+tag
        command = [sys.executable, str(DRIVER), fulltag, 'validator', 'CacheTrust', '-j', '4',
                   '--cache', str(self.cache), '--root', 'ReplayTrust.leaf',
                   '--root', 'ReplayTrust.label_eq', *args]
        env = {**os.environ, 'LEAN_PATH': str(fixture)}
        with (RAW/f'{fulltag}.driver.log').open('w') as out:
            result = subprocess.run(command, cwd=ROOT, env=env, stdout=out, stderr=subprocess.STDOUT)
        assert (result.returncode == 0) == expect, (fulltag, result.returncode)
        return json.loads((self.directory(tag)/'meta.json').read_text())

    def graph(self, tag):
        return json.loads((self.directory(tag)/'graph.json').read_text())

    def audit(self, tag):
        return json.loads((self.directory(tag)/'audit.json').read_text())


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--tag', default='trust-'+datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%S'))
    suite = Suite(parser.parse_args().tag)
    results = {'start': datetime.datetime.now(datetime.timezone.utc).isoformat()}
    one = suite.compile('v1', 1)
    two = suite.compile('v2', 2)
    cold = suite.run('cold', one, '--cold')
    warm = suite.run('warm', one)
    assert warm['misses'] == 0 and warm['hits'] == cold['misses']
    g1 = suite.graph('cold')
    db = sqlite3.connect(suite.cache/'entries.sqlite3')
    key = g1['ReplayTrust.mid']['key']
    record, mac = db.execute('SELECT record, mac FROM entries WHERE key=?', (key,)).fetchone()
    data = json.loads(record)
    data['run'] = 'tampered-record'
    db.execute('UPDATE entries SET record=? WHERE key=?', (json.dumps(data).encode(), key))
    db.commit()
    tamper = suite.run('tamper-record', one)
    assert tamper['misses'] == 1 and tamper['cache_writes'] == 1
    assert tamper['rejected_entries'] == [['ReplayTrust.mid', 'bad authentication']]
    other_key = g1['ReplayTrust.last']['key']
    wrong_record, wrong_mac = db.execute('SELECT record, mac FROM entries WHERE key=?', (other_key,)).fetchone()
    db.execute('UPDATE entries SET record=?, mac=? WHERE key=?', (wrong_record, wrong_mac, key))
    db.commit()
    wrong_key = suite.run('wrong-key', one)
    assert wrong_key['misses'] == 1 and wrong_key['cache_writes'] == 1
    assert wrong_key['rejected_entries'] == [['ReplayTrust.mid', 'bad record']]
    changed = suite.run('changed-dependency', two)
    g2 = suite.graph('changed-dependency')
    affected = {'ReplayTrust.dep'}
    while True:
        expanded = affected | {n for n, v in g1.items() if set(v['deps']) & affected}
        if expanded == affected:
            break
        affected = expanded
    different = {n for n in g1 if g1[n]['key'] != g2[n]['key']}
    assert different == affected, (different, affected)
    assert changed['misses'] == len(affected)
    toolchain = suite.run('changed-toolchain', two, '--identity-salt', 'different-toolchain-test')
    assert toolchain['hits'] == 0 and toolchain['misses'] == cold['misses']
    audit0, audit1 = suite.audit('cold'), suite.audit('warm')
    assert audit0 == audit1 and audit1['closure_constants'] > 0
    probes = {
        'sorry': '\nnamespace ReplayTrust\ntheorem bad : False := sorryAx False Bool.true\nend ReplayTrust\n',
        'extern': '\nnamespace ReplayTrust\n@[extern "ck1d_test_external"] def bad : Nat := 0\nend ReplayTrust\n',
        'implemented-by': '\nnamespace ReplayTrust\ndef replacement : Nat := 1\n@[implemented_by replacement] def bad : Nat := 0\nend ReplayTrust\n',
        'native': '\nnamespace Lean\naxiom ofReduceBool : False\nend Lean\nnamespace ReplayTrust\ntheorem bad : False := Lean.ofReduceBool\nend ReplayTrust\n',
    }
    probe_results = {}
    for name, text in probes.items():
        fixture = suite.compile(name, 1, text)
        rejected = suite.run('audit-'+name, fixture, '--root', 'ReplayTrust.bad', expect=False)
        report = suite.audit('audit-'+name)
        assert report['violations'] and rejected.get('cache_writes', 0) == 0
        probe_results[name] = {'violations': report['violations'], 'cache_writes': 0}
    results.update(status='passed', cold_units=cold['misses'], warm_hits=warm['hits'],
                   tampered_record={'misses': tamper['misses'], 'reason': tamper['rejected_entries']},
                   wrong_key={'misses': wrong_key['misses'], 'reason': wrong_key['rejected_entries']},
                   changed_dependency={'misses': changed['misses'], 'affected': sorted(affected),
                                       'exactly_all_dependents_changed': different == affected},
                   changed_toolchain={'hits': toolchain['hits'], 'misses': toolchain['misses'],
                                      'perturbation': 'explicit identity salt; same installed Lean'},
                   audit_every_run={'warm_closure_constants': audit1['closure_constants'],
                                    'same_fresh_report': audit0 == audit1, 'probes': probe_results})
    db.close()
    (RAW/(suite.prefix+'-results.json')).write_text(json.dumps(results, indent=2))
    print(json.dumps(results, indent=2))
    return 0


if __name__ == '__main__':
    sys.exit(main())
