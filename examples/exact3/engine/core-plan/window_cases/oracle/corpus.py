"""Preserve original test identities and call order across deduplicated K inputs."""
from collections import Counter, defaultdict
import csv
import hashlib
import json
from pathlib import Path
import re
import struct
import zlib

from frames import batches, suite, windows
from observe import HERE, PORT

FILTERS = ['state::list::revealed_tests::', 'state::list::work_tests::', 'eager_lists::']
EXTRA = 'lists::index::cp_window_cases_boundaries'


def inventory(rust, copy=None):
    rows = {}
    with (HERE.parent / 'coverage.csv').open() as f:
        for record in csv.DictReader(f):
            path = Path(record['rust_path'])
            src = (rust / path).read_bytes()
            if copy:
                assert src == (copy / path).read_bytes(), path
            assert len(src.splitlines()) == int(record['rust_lines'])
            namespace = path.stem
            if 'src' in path.parts:
                namespace = 'state::list::' + ('work_tests::' if 'work_tests' in path.parts else '') + namespace
            names = re.findall(r'(#\[cfg\(exact_host_appkit\)\]\n)?#\[test\]\nfn (\w+)\(', src.decode())
            assert len(names) == src.count(b'#[test]')
            rows.update({namespace+'::'+name: bool(cfg) for cfg, name in names})
    assert len(rows) == 91 and sum(rows.values()) == 12
    return rows


def expected(rows, config):
    if config == 'appkit':
        return {k for k in rows if k.startswith(FILTERS[0])}
    return {k for k, cfg in rows.items() if not cfg}


def events(text):
    traces = defaultdict(list)
    for case, event in re.findall(r'^EVENT (\S+) (.*)$', text, re.M):
        traces[case].append(event)
    return dict(traces)


def digest(blob):
    return hashlib.sha256(blob).hexdigest()


def collect(logs, work, rust, evidence, vectors):
    rows = inventory(rust, work / 'probe')
    cases = {}
    plans = {}
    by_name = {}
    queries = []
    summary = {}
    for config, log in logs.items():
        names = expected(rows, config)
        if config == 'appkit':
            names.add(EXTRA)
        executed = re.findall(r'^test (\S+) \.\.\.', log, re.M)
        assert Counter(executed) == Counter(names), (names-set(executed), set(executed)-names)
        trace = events(log)
        cases[config] = entries = {name:dict(events=trace.get(name, []), windows=[], plans=[])
                                   for name in sorted(names)}
        for name, args, reply in windows(log):
            queries.append((name, args, reply))
            entries[name]['windows'].append([args, reply])
        for name, handle in re.findall(r'PLAN (\S+) ([a-f0-9]{16})$', log, re.M):
            if handle not in by_name:
                blob = (work / 'plans' / handle).read_bytes()
                by_name[handle] = digest(blob)
                plans[digest(blob)] = blob
            entries[name]['plans'].append(by_name[handle])
        for name, calls in entries.items():
            assert calls['windows'] or calls['plans'] or (
                '::page_tests::' in name and any(e.startswith('delivery ') for e in calls['events'])), name
            if name.startswith('eager_lists::'):
                assert calls['plans'], name
        summary[config] = dict(tests=len(entries), plan_calls=sum(len(c['plans']) for c in entries.values()),
                               windows=sum(len(c['windows']) for c in entries.values()),
                               events=Counter(e.split()[0] for group in trace.values() for e in group))
    data = json.dumps(cases, separators=(',', ':'), sort_keys=True).encode()
    vectors('cases.z', data)
    blobs = sorted(plans.values(), key=lambda x: (len(x), x))
    vectors('plans.z', b''.join(struct.pack('<I', len(b))+b for b in blobs))
    evidence.update(corpus=summary, test_files=6, rust_cases=len(rows))
    return cases


def inputs():
    cases = json.loads(zlib.decompress((HERE/'cases.z').read_bytes()))
    data = zlib.decompress((HERE/'plans.z').read_bytes())
    plans = []
    pos = 0
    while pos < len(data):
        size, = struct.unpack_from('<I', data, pos)
        pos += 4
        plans.append(data[pos:pos+size])
        pos += size
    assert pos == len(data)
    wanted = {p for entries in cases.values() for c in entries.values() for p in c['plans']}
    assert wanted == set(map(digest, plans))
    queries = [(name, tuple(args), tuple(reply)) for entries in cases.values()
               for name, c in entries.items() for args, reply in c['windows']]
    return cases, plans, queries
