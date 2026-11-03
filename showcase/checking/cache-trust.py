#!/usr/bin/env python3
"""Real guarded cache trust runs; tiny oleans outside validator sources.
Usage (repo root): python3 showcase/checking/cache-trust.py [--tag PREFIX] [--mode process|shared]
  [--output-root raw/ck1e] [--deadline ISO_UTC]
Default PREFIX has a UTC timestamp. Output: raw/ck1e/PREFIX-results.json and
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
import importlib.machinery
import types

ROOT = Path(__file__).resolve().parents[2]
RAW = ROOT/'raw/ck1e'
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
    def __init__(self, prefix, mode, deadline=None):
        self.prefix = prefix
        self.mode = mode
        self.deadline = deadline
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

    def run(self, tag, fixture, *args, expect=True, driver=DRIVER):
        fulltag = self.prefix+'-'+tag
        command = [sys.executable, str(driver), fulltag, 'validator', 'CacheTrust', '-j', '4',
                   '--cache', str(self.cache), '--mode', self.mode, '--root', 'ReplayTrust.leaf',
                   '--root', 'ReplayTrust.label_eq', '--output-root', str(RAW), *args]
        if self.deadline:
            command.extend(['--deadline', self.deadline])
        env = {**os.environ, 'LEAN_PATH': str(fixture)}
        with (RAW/f'{fulltag}.driver.log').open('w') as out:
            result = subprocess.run(command, cwd=ROOT, env=env, stdout=out, stderr=subprocess.STDOUT)
        assert (result.returncode == 0) == expect, (fulltag, result.returncode)
        return json.loads((self.directory(tag)/'meta.json').read_text())

    def graph(self, tag):
        return json.loads((self.directory(tag)/'graph.json').read_text())

    def audit(self, tag):
        return json.loads((self.directory(tag)/'audit.json').read_text())


def scheduler_regression(suite, fixture):
    module = types.ModuleType('replay_scheduler_test')
    module.__file__ = str(DRIVER)
    importlib.machinery.SourceFileLoader(module.__name__, str(DRIVER)).exec_module(module)
    workers = [types.SimpleNamespace(number=i, current_rss=25e9, baseline_rss=3e9,
                                    reservation=0, job=None) for i in range(2)]
    attempted = set()
    assert all(module.admission_bytes(workers, w, 28e9, 'process', 0, 2e9) > 50e9 for w in workers)
    recycled = []
    while all(module.admission_bytes(workers, w, 28e9, 'process', 0, 2e9) > 50e9 for w in workers):
        old = module.recycle_candidate(workers, attempted)
        assert old is not None
        attempted.add(old.number)
        recycled.append(old.number)
        old.current_rss = old.baseline_rss
    assert len(recycled) == 1
    attempted.update(w.number for w in workers)
    assert module.recycle_candidate(workers, attempted) is None
    # Busy workers cannot be recycled; newly imported workers cannot loop forever
    # when even their baseline plus the task reservation exceeds the budget.
    workers[0].job, workers[0].current_rss = 'busy', 27e9
    workers[1].current_rss = workers[1].baseline_rss
    assert module.recycle_candidate(workers, set()) is None
    small = [types.SimpleNamespace(number=i, current_rss=3.001e9, baseline_rss=3e9,
                                   reservation=0, job=None) for i in range(2)]
    assert module.admission_bytes(small, small[0], 3e9, 'process', 0, 0) > 6.0015e9
    reclaim = module.recycle_candidate(small, set())
    assert reclaim is not None, 'small retained heaps can also block admission'
    reclaim.current_rss = reclaim.baseline_rss
    assert module.admission_bytes(small, small[0], 3e9, 'process', 0, 0) <= 6.0015e9

    if suite.mode != 'process':
        return {'policy': 'passed', 'integration': 'process mode only'}
    harness = RAW/(suite.prefix+'-recycle-harness.py')
    harness.write_text('''import importlib.machinery, json, sys, types
m = types.ModuleType('recycle_driver')
m.__file__ = DRIVER
importlib.machinery.SourceFileLoader(m.__name__, DRIVER).exec_module(m)
retained = {}
rss, read = m.Memory.rss, m.Worker.read
def retained_rss(self, pid):
    return max(rss(self, pid), retained[pid]) if pid in retained else rss(self, pid)
def completed(self):
    rows = read(self)
    if len(retained) < 2 and any(row[0] == 'accepted' for row in rows):
        retained[self.process.pid] = (27 if self.number == 1 else 25)*1_000_000_000
        self.current_rss = retained[self.process.pid]
    # RESTART_IMPORT_PROBE
    return rows
m.Memory.rss, m.Worker.read = retained_rss, completed
sys.setrecursionlimit(100000)
sys.exit(m.main())
'''.replace('DRIVER', repr(str(DRIVER))))
    probe = Suite(suite.prefix+'-recycle', 'process', suite.deadline)
    result = probe.run('cold', fixture, '--cold', '-j', '2', '--memory-budget-gb', '32', driver=harness)
    assert result['worker_recycles'] and result['cache_writes'] == result['misses']
    assert result['worker_recycles'][0]['worker'] == 1, 'exercise a nonzero logical slot'
    events = [json.loads(line) for line in (probe.directory('cold')/'events.jsonl').read_text().splitlines()]
    recycled_workers = set()
    resent = False
    for event in events:
        if 'recycle' in event:
            recycled_workers.add(event['recycle']['worker'])
        if 'begin' in event and event['worker'] in recycled_workers and event['installs']:
            resent = True
    assert resent, 'restarted worker must receive dependencies again'
    changed_import = RAW/(suite.prefix+'-changed-import-harness.py')
    changed_import.write_text(harness.read_text().replace('    # RESTART_IMPORT_PROBE', '''    if self.directory.name.startswith('recycle-') and any(row[0] == 'ready' for row in rows):
        path = self.directory/'manifest.json'
        manifest = json.loads(path.read_text())
        manifest[3].append(['Unexpected.Import', [], []])
        path.write_text(json.dumps(manifest))'''))
    rejected = probe.run('changed-import', fixture, '--cold', '-j', '2',
                         '--memory-budget-gb', '32', driver=changed_import, expect=False)
    assert 'recycled worker import manifest changed' in rejected['error']
    return {'policy': 'passed', 'real_worker_restart': 'passed', 'dependencies_resent': resent,
            'changed_restart_import_rejected': True, 'nonzero_logical_slot': True,
            'recycles': len(result['worker_recycles']), 'synthetic_retained_gb': [25, 27],
            'actual_large_allocation': False}


def main():
    global RAW
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--tag', default='trust-'+datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%S'))
    parser.add_argument('--mode', choices=['process', 'shared'], default='process')
    parser.add_argument('--output-root', type=Path, default=RAW)
    parser.add_argument('--deadline')
    args = parser.parse_args()
    RAW = args.output_root.resolve()
    RAW.mkdir(parents=True, exist_ok=True)
    suite = Suite(args.tag, args.mode, args.deadline)
    results = {'start': datetime.datetime.now(datetime.timezone.utc).isoformat()}
    one = suite.compile('v1', 1)
    two = suite.compile('v2', 2)
    results['idle_memory_regression'] = scheduler_regression(suite, one)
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
    assert changed['inventory']['reexported'] == [['CacheTrust', 0]], changed['inventory']
    invdb = sqlite3.connect(suite.cache/'entries.sqlite3')
    invkey, invrecord = None, None
    # Choose the current fixture's authenticated export by its binding.
    for k, r in invdb.execute('SELECT key, record FROM inventories'):
        o = json.loads(r)
        if o['binding']['module'] == 'CacheTrust' and o['run'].endswith('changed-dependency'):
            invkey, invrecord = k, r
    assert invkey
    obj = json.loads(invrecord)
    obj['constants']['ReplayTrust.dep']['content'] = '00'*32
    invdb.execute('UPDATE inventories SET record=? WHERE key=?', (json.dumps(obj).encode(), invkey))
    invdb.commit()
    invtamper = suite.run('tamper-inventory', two)
    assert invtamper['inventory']['rejected'] == [['CacheTrust', 0]]
    assert invtamper['inventory']['reexported'] == [['CacheTrust', 0]] and invtamper['misses'] == 0
    # A valid MAC under a different physical-part binding is still not a memo hit.
    other_record = other_mac = None
    for r, mac in invdb.execute('SELECT record, mac FROM inventories'):
        if json.loads(r)['binding']['module'] == 'Init.Prelude':
            other_record, other_mac = r, mac
            break
    assert other_record is not None
    invdb.execute('UPDATE inventories SET record=?, mac=? WHERE key=?', (other_record, other_mac, invkey))
    invdb.commit()
    invwrong = suite.run('wrong-inventory-binding', two)
    assert invwrong['inventory']['rejected'] == [['CacheTrust', 0]]
    assert invwrong['inventory']['reexported'] == [['CacheTrust', 0]] and invwrong['misses'] == 0
    # Execute a real source-hash change, retaining the same resolved repository
    # root so only the tool identity changes, not the fixture or toolchain.
    copydir = RAW/(suite.prefix+'-changed-tool-source')
    copydir.mkdir()
    copied_tool = copydir/'replay-cache'
    copied_tool.write_text(DRIVER.read_text().replace(
        'ROOT = Path(__file__).resolve().parents[2]', 'ROOT = Path('+repr(str(ROOT))+')') +
        '\n# Actual tool source-hash perturbation for the trust suite.\n')
    toolchange = suite.run('changed-tool', two, driver=copied_tool)
    assert toolchange['identity']['tool_sha256'] != cold['identity']['tool_sha256']
    assert toolchange['identity']['lean_binary_sha256'] == cold['identity']['lean_binary_sha256']
    assert toolchange['hits'] == 0 and toolchange['inventory']['hits'] == 0
    invdb.close()
    toolchain = suite.run('changed-toolchain', two, '--identity-salt', 'different-toolchain-test')
    assert toolchain['hits'] == 0 and toolchain['misses'] == cold['misses']
    assert toolchain['inventory']['hits'] == 0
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
    results.update(status='passed', mode=suite.mode,
                   inventory_tamper=invtamper['inventory'], changed_part=changed['inventory'],
                   inventory_wrong_binding=invwrong['inventory'],
                   tool_change={'hits': toolchange['hits'], 'inventory_hits': toolchange['inventory']['hits'],
                                'actual_source_hash_changed': True, 'same_lean_binary': True}, cold_units=cold['misses'], warm_hits=warm['hits'],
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
