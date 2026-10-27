#!/usr/bin/env python3
"""Exercise collector scheduling/export/refusal without fabricating PMU evidence.

@ref LLP 0002.003#36-benchmark-discipline — mock outputs stay in a temporary directory.
"""
from contextlib import redirect_stdout
import importlib.util
import io
import json
from pathlib import Path
import plistlib
import re
import shutil
import subprocess
import tempfile
import xml.etree.ElementTree as ET

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location('collector', HERE / 'collect.py')
m = importlib.util.module_from_spec(spec)
spec.loader.exec_module(m)
plans = json.loads((HERE / 'plans.json').read_text())
original_root = m.ROOT


def expect_failure(call, phrase):
    try:
        call()
    except (AssertionError, RuntimeError) as error:
        assert phrase in str(error), (phrase, str(error))
    else:
        raise AssertionError('Expected failure: ' + phrase)


with tempfile.TemporaryDirectory(prefix='laser-pmu-check-') as directory:
    temp = Path(directory)
    m.HERE = temp
    m.OUT = temp / 'collected'
    for filename in ('pins.json', 'plans.json', 'collect.sh'):
        shutil.copy2(HERE / filename, temp / filename)
    shutil.copytree(HERE / 'templates', temp / 'templates')
    state = {}
    recordings = []
    fault = None

    def mock_command(args, stem, timeout=60):
        args = list(map(str, args))
        if args[:2] == ['sysctl', '-n']:
            return str({'hw.cputype': 0x100000c, 'hw.cpusubtype': 2, 'hw.cpufamily': 0x7db56df1}[args[2]])
        if '--show-recording-options' in args:
            template = plistlib.loads(Path(args[args.index('--template') + 1]).read_bytes())
            options = next(json.loads(x) for x in template['$objects']
                           if isinstance(x, bytes) and b'configurationType' in x)
            return json.dumps({'CPU Counters': options})
        if args[:4] == ['xcrun', 'xctrace', 'list', 'instruments']:
            return 'CPU Counters\n'
        if args[:3] == ['xcrun', 'xctrace', 'record']:
            assert '--launch' in args and '--cycles' in args, args
            assert args[-1] == '1000', args
            template = Path(args[args.index('--template') + 1])
            plan = next(p for p in plans if p['name'] == template.stem)
            trace = Path(args[args.index('--output') + 1])
            assert not trace.exists(), trace
            trace.mkdir()
            state[str(trace)] = plan
            recordings.append(trace.stem)
            target = Path(args[args.index('--target-stdout') + 1])
            result = dict(iterations=1000, cycles=1, instructions=1, tokens=259741,
                          refusals=0, consumed=1451061)
            target.write_text(json.dumps(result) + '\n')
            return 'MOCK ONLY; no recording made'
        if args[:3] == ['xcrun', 'xctrace', 'export']:
            trace = args[args.index('--input') + 1]
            plan = state[trace]
            path = Path(args[args.index('--output') + 1])
            assert not path.exists(), path
            if '--toc' in args:
                root = ET.Element('trace-toc')
                data = ET.SubElement(ET.SubElement(root, 'run', number='1'), 'data')
                if fault != 'omit-pmc':
                    ET.SubElement(data, 'table', schema='cpu-pmc-value')
                ET.SubElement(data, 'table', schema='counters-profile',
                              trigger='time' if fault == 'trigger' else plan['trigger'])
            else:
                xpath = args[args.index('--xpath') + 1]
                assert re.fullmatch(r'/trace-toc/run\[@number="1"\]/data/table\[[12]\]', xpath), xpath
                root = ET.Element('trace-query-result')
                if fault != 'empty':
                    names = plan['events'][:-1] if fault == 'missing-event' else plan['events']
                    for event in names:
                        ET.SubElement(ET.SubElement(root, 'row'), 'pmc-event-name').text = event
            ET.ElementTree(root).write(path)
            return ''
        return 'MOCK ONLY'

    m.command = mock_command
    with redirect_stdout(io.StringIO()):
        m.main()
    assert len(recordings) == 64 and len(set(recordings)) == 64
    assert json.loads((m.OUT / 'complete.json').read_text())['runs'] == 64
    assert len(list(m.OUT.glob('*.toc.xml'))) == 64
    assert len(list(m.OUT.glob('*.r1.t*.xml'))) == 128
    before = {str(p): m.digest(p) for p in m.OUT.rglob('*') if p.is_file()}
    expect_failure(m.main, 'Refusing to overwrite')
    after = {str(p): m.digest(p) for p in m.OUT.rglob('*') if p.is_file()}
    assert before == after
    result = subprocess.run(['sh', str(temp / 'collect.sh')], capture_output=True, text=True)
    assert result.returncode == 2 and 'Refusing to overwrite' in result.stderr
    result = subprocess.run(['sh', str(HERE / 'collect.sh'), 'extra'], capture_output=True, text=True)
    assert result.returncode == 2 and 'takes no arguments' in result.stderr
    print('PASS: 64 unique mock runs, 64 ToCs, 128 XML exports; Python/shell overwrite refusal; argument refusal')

    fault = 'omit-pmc'
    trace = temp / 'profile-only.trace'
    state[str(trace)] = plans[0]
    outputs = m.export_tables(trace, 'profile-only', plans[0], {})
    assert len(outputs) == 1 and outputs[0]['schema'] == 'counters-profile'
    print('PASS: counters-profile values remain collectable when the optional cpu-pmc-value table is absent')

    for mode, phrase in [('empty', 'empty counters-profile'), ('missing-event', 'requested event absent'),
                         ('trigger', 'wrong sampling trigger')]:
        fault = mode
        pmi = plans[-1]
        trace = temp / (mode + '.trace')
        state[str(trace)] = pmi
        expect_failure(lambda: m.export_tables(trace, mode, pmi, {}), phrase)
    print('PASS: empty exports, missing events, and incorrect PMI trigger are rejected')

    bad = json.loads((temp / 'pins.json').read_text())
    bad['files'][bad['input']] = '0' * 64
    (temp / 'pins.json').write_text(json.dumps(bad))
    m.OUT = temp / 'changed-input'
    expect_failure(m.main, 'Pinned input changed')
    assert not m.OUT.exists()
    print('PASS: changed input rejected before output creation')
    m.ROOT = original_root

print('All outputs above were mocks in a deleted temporary directory; no hardware counter result exists.')
