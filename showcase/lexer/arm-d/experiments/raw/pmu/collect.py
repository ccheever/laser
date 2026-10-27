#!/usr/bin/env python3
"""No-input, exclusive-output CPU Counters collection; no proof or receipt.

@ref LLP 0002.003#36-benchmark-discipline — keep measured images and input pinned.
"""
import base64
import hashlib
import json
import os
from pathlib import Path
import plistlib
import subprocess
import sys
import xml.etree.ElementTree as ET

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[5]
OUT = HERE / 'collected'
ITERATIONS = 1000


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def write_json(path, value):
    with path.open('x') as stream:
        json.dump(value, stream, indent=2)
        stream.write('\n')


def utc():
    return subprocess.check_output(['date', '-u', '+%Y-%m-%dT%H:%M:%SZ'], text=True).strip()


def stamp(message):
    line = utc() + ' ' + message
    print(line, flush=True)
    with (OUT / 'milestones.txt').open('a') as stream:
        stream.write(line + '\n')


def command(args, stem, timeout=60):
    args = list(map(str, args))
    with (OUT / 'commands.jsonl').open('a') as stream:
        stream.write(json.dumps({'utc': utc(), 'argv': args}) + '\n')
    with (OUT / (stem + '.stdout')).open('x') as stdout, (
            OUT / (stem + '.stderr')).open('x') as stderr:
        result = subprocess.run(args, cwd=ROOT, stdout=stdout, stderr=stderr, timeout=timeout)
    if result.returncode:
        raise RuntimeError(f'{stem}: exit {result.returncode}; retained stdout/stderr in {OUT}')
    return (OUT / (stem + '.stdout')).read_text()


def options_json(text):
    decoder = json.JSONDecoder()
    for at, char in enumerate(text):
        if char != '{':
            continue
        try:
            result, _ = decoder.raw_decode(text[at:])
        except json.JSONDecodeError:
            continue
        if isinstance(result, dict) and 'CPU Counters' in result:
            return result['CPU Counters']
    raise ValueError('xctrace did not print CPU Counters recording options')


def event_name(encoded):
    archive = plistlib.loads(base64.b64decode(encoded))
    objects = archive['$objects']
    event = objects[archive['$top']['root'].data]
    return objects[event['_aliasOrMnemonic'].data]


def check_options(options, plan):
    assert options['configurationType'] == {'manual': {}}, options
    assert options['countingLevel'] == 'EL0', options
    assert [event_name(x) for x in options['allEventsAndFormulas']] == plan['events'], plan
    assert options['sampleByTime'] == (plan['trigger'] == 'time'), plan
    if plan['trigger'] == 'pmi':
        assert options['pmiEventAliasOrMnemonic'] == 'BRANCH_MISPRED_NONSPEC', options
        assert options['pmiThreshold'] == 16384, options


def active_database():
    def value(name):
        return int(command(['sysctl', '-n', name], name).strip()) & 0xffffffff
    cpu_type, subtype, family = [value(x) for x in ('hw.cputype', 'hw.cpusubtype', 'hw.cpufamily')]
    path = Path('/usr/share/kpep') / f'cpu_{cpu_type:x}_{subtype:x}_{family:x}.plist'
    if not path.is_file():
        # Some hosts report a different executable subtype for the same CPU family.
        matches = sorted(Path('/usr/share/kpep').glob(f'cpu_{cpu_type:x}_*_{family:x}.plist'))
        if not matches:
            raise RuntimeError(f'No kpep database for active CPU family {family:x}')
        databases = [plistlib.loads(p.read_bytes())['system']['cpu'] for p in matches]
        assert all(d == databases[0] for d in databases), 'CPU subtype databases disagree'
        path = matches[0]
    data = plistlib.loads(path.read_bytes())
    write_json(OUT / 'active-kpep.json', {'path': str(path), 'sha256': digest(path), 'database': data})
    return data['system']['cpu']


def export_tables(trace, stem, plan, aliases):
    toc = OUT / (stem + '.toc.xml')
    command(['xcrun', 'xctrace', 'export', '--input', trace, '--toc', '--output', toc], stem + '-toc')
    tree = ET.parse(toc)
    tables = []
    for run in tree.getroot().findall('run'):
        for index, table in enumerate(run.findall('./data/table'), 1):
            schema = table.get('schema', '')
            if schema in ('cpu-pmc-value', 'counters-profile') or any(
                    word in schema for word in ('binary', 'dyld', 'process-info', 'thread-info')):
                tables.append((run.get('number'), index, table))
    # Some template/modeler combinations expose values only inside counters-profile.
    required = {'counters-profile'}
    assert required <= {t.get('schema') for _, _, t in tables}, f'{stem}: missing counter tables'
    counter_text = []
    outputs = []
    for run, index, table in tables:
        schema = table.get('schema')
        xml = OUT / f'{stem}.r{run}.t{index}.{schema}.xml'
        xpath = f'/trace-toc/run[@number="{run}"]/data/table[{index}]'
        command(['xcrun', 'xctrace', 'export', '--input', trace, '--xpath', xpath,
                 '--output', xml], f'{stem}-export-r{run}-t{index}', timeout=60)
        root = ET.parse(xml).getroot()
        rows = sum(1 for _ in root.iter('row'))
        outputs.append({'path': xml.name, 'schema': schema, 'rows': rows, 'sha256': digest(xml)})
        if schema in ('cpu-pmc-value', 'counters-profile'):
            counter_text.extend([ET.tostring(table, encoding='unicode'), xml.read_text()])
        if schema in required:
            assert rows > 0, f'{stem}: empty {schema}'
        if schema == 'counters-profile':
            assert table.get('trigger') == plan['trigger'], f'{stem}: wrong sampling trigger'
    text = '\n'.join(counter_text)
    for event in plan['events']:
        names = {event, aliases.get(event, event)}
        assert any(name in text for name in names), f'{stem}: requested event absent: {event}'
    return outputs


def main():
    if len(sys.argv) != 1:
        raise RuntimeError('collect.py takes no arguments')
    if OUT.exists() or OUT.is_symlink():
        raise RuntimeError(f'Refusing to overwrite existing output: {OUT}')
    pins = json.loads((HERE / 'pins.json').read_text())
    plans = json.loads((HERE / 'plans.json').read_text())
    for relative, sha in pins['files'].items():
        path = ROOT / relative
        assert digest(path) == sha, f'Pinned input changed: {path}'
    OUT.mkdir()  # Exclusive creation protects concurrent launches and partial recordings.
    stamp('collection start; every run uses ordinary images, dev concatenation only')
    command(['uname', '-a'], 'uname')
    command(['sw_vers'], 'sw-vers')
    command(['xcrun', 'xctrace', 'version'], 'xctrace-version')
    instruments = command(['xcrun', 'xctrace', 'list', 'instruments'], 'instruments')
    assert 'CPU Counters' in instruments, 'CPU Counters instrument unavailable'
    cpu = active_database()
    events = cpu['events']
    aliases = cpu.get('aliases', {})
    selected = {}
    for plan in plans:
        for name in plan['events']:
            mnemonic = aliases.get(name, name)
            assert mnemonic in events, f'Active CPU does not expose {name}; no substitution made'
            selected[name] = {'mnemonic': mnemonic, **events[mnemonic]}
        if plan['trigger'] == 'pmi':
            assert events['BRANCH_MISPRED_NONSPEC'].get('pc_capture_counters_mask', 0), 'No branch PC capture'
        template = HERE / 'templates' / (plan['name'] + '.tracetemplate')
        text = command(['xcrun', 'xctrace', 'record', '--template', template,
                        '--show-recording-options'], 'options-' + plan['name'])
        check_options(options_json(text), plan)
    write_json(OUT / 'used-events.json', selected)
    write_json(OUT / 'workload.json', {'input': pins['input'], 'iterations': ITERATIONS,
                                     'warmups': 5, 'images': pins['images'], 'plans': plans})
    input_path = ROOT / pins['input']
    completed = []
    for repetition in (1, 2):
        session_plans = plans if repetition == 1 else list(reversed(plans))
        for group, plan in enumerate(session_plans):
            names = list(pins['images'])
            rotation = group % len(names)
            names = names[rotation:] + names[:rotation]
            if repetition == 2:
                names.reverse()
            for name in names:
                stem = f'r{repetition}-{plan["name"]}-{name}'
                trace = OUT / (stem + '.trace')
                target = OUT / (stem + '.target.jsonl')
                assert not trace.exists() and not target.exists(), stem
                stamp(stem + ' start')
                command(['xcrun', 'xctrace', 'record', '--template',
                         HERE / 'templates' / (plan['name'] + '.tracetemplate'),
                         '--no-prompt', '--time-limit', '30s', '--output', trace,
                         '--run-name', stem, '--target-stdout', target, '--launch', '--',
                         ROOT / pins['images'][name], '--cycles', input_path, str(ITERATIONS)],
                        stem + '-record', timeout=60)
                rows = [json.loads(line) for line in target.read_text().splitlines() if line.startswith('{')]
                assert len(rows) == 1, f'{stem}: missing or ambiguous workload result'
                result = rows[0]
                assert result['iterations'] == ITERATIONS, stem
                assert (result['tokens'], result['refusals'], result['consumed']) == (259741, 0, 1451061), stem
                assert result['cycles'] > 0 and result['instructions'] > 0, stem
                outputs = export_tables(trace, stem, plan, aliases)
                row = {'run': stem, 'utc': utc(), 'imageSha256': pins['files'][pins['images'][name]],
                       'workload': result, 'exports': outputs}
                completed.append(row)
                with (OUT / 'completed.jsonl').open('a') as stream:
                    stream.write(json.dumps(row) + '\n')
                stamp(stem + ' recorded and exported')
    assert len(completed) == 2 * len(plans) * len(pins['images'])
    write_json(OUT / 'complete.json', {'runs': len(completed), 'utc': utc(),
                                     'status': 'collected; attribution and normalization still required'})
    stamp(f'M1: {len(completed)} recordings exported; relaunch lane for attribution before tuning')


if __name__ == '__main__':
    try:
        main()
    except Exception as error:
        print(f'Collection stopped: {error}', file=sys.stderr)
        sys.exit(1)
