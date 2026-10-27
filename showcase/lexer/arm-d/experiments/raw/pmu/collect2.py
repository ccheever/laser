#!/usr/bin/env python3
"""One reversed repetition of the seven time plans; preserve the first collection.

@ref LLP 0002.003#36-benchmark-discipline — repeat partial samples independently.
"""
import json
from pathlib import Path
import sys

import collect as evidence

HERE = Path(__file__).resolve().parent
OUT = HERE / 'collected2'


def main():
    if len(sys.argv) != 1:
        raise RuntimeError('collect2.py takes no arguments')
    if OUT.exists() or OUT.is_symlink():
        raise RuntimeError(f'Refusing to overwrite existing output: {OUT}')
    pins = json.loads((HERE / 'pins.json').read_text())
    for relative, sha in pins['files'].items():
        path = evidence.ROOT / relative
        assert evidence.digest(path) == sha, f'Pinned input changed: {path}'
    plans = [p for p in json.loads((HERE / 'plans.json').read_text()) if p['trigger'] == 'time']
    assert len(plans) == 7 and all(p['name'] != 'pmi-branches' for p in plans)
    OUT.mkdir()
    evidence.OUT = OUT
    evidence.stamp('collection2 start: 7 time plans, 4 images, 1000 calls; user stacks; NO PMI')
    cpu = evidence.active_database()
    aliases = cpu.get('aliases', {})
    selected = {}
    for plan in plans:
        for event in plan['events']:
            mnemonic = aliases.get(event, event)
            assert mnemonic in cpu['events'], event
            selected[event] = {'mnemonic': mnemonic, **cpu['events'][mnemonic]}
        template = HERE / 'templates' / (plan['name'] + '.tracetemplate')
        options = evidence.command(['xcrun', 'xctrace', 'record', '--template', template,
                                    '--show-recording-options'], 'options-' + plan['name'])
        evidence.check_options(evidence.options_json(options), plan)
    evidence.write_json(OUT / 'used-events.json', selected)
    evidence.write_json(OUT / 'workload.json', dict(input=pins['input'], iterations=1000,
                         warmups=5, images=pins['images'], plans=list(reversed(plans))))
    completed = []
    for group, plan in enumerate(reversed(plans)):
        names = list(pins['images'])
        rotation = group % len(names)
        names = list(reversed(names[rotation:] + names[:rotation]))
        for image in names:
            stem = f'r2-{plan["name"]}-{image}'
            trace = OUT / (stem + '.trace')
            target = OUT / (stem + '.target.jsonl')
            assert not trace.exists() and not target.exists(), stem
            evidence.stamp(stem + ' start')
            evidence.command(['xcrun', 'xctrace', 'record', '--template',
                HERE / 'templates' / (plan['name'] + '.tracetemplate'), '--no-prompt',
                '--time-limit', '30s', '--output', trace, '--run-name', stem,
                '--target-stdout', target, '--launch', '--',
                evidence.ROOT / pins['images'][image], '--cycles',
                evidence.ROOT / pins['input'], '1000'], stem + '-record', timeout=60)
            rows = [json.loads(line) for line in target.read_text().splitlines() if line.startswith('{')]
            assert len(rows) == 1, stem
            result = rows[0]
            assert result['iterations'] == 1000, stem
            assert (result['tokens'], result['refusals'], result['consumed']) == (259741, 0, 1451061), stem
            assert result['cycles'] > 0 and result['instructions'] > 0, stem
            outputs = evidence.export_tables(trace, stem, plan, aliases)
            row = dict(run=stem, utc=evidence.utc(), workload=result, exports=outputs,
                       imageSha256=pins['files'][pins['images'][image]])
            with (OUT / 'completed.jsonl').open('a') as stream:
                stream.write(json.dumps(row) + '\n')
            completed.append(row)
            evidence.stamp(stem + ' recorded and exported')
    assert len(completed) == 28
    evidence.write_json(OUT / 'complete.json', dict(runs=28, utc=evidence.utc(), status='time-only repetition complete'))
    evidence.stamp('M1 repetition2: all 28 time recordings exported')


if __name__ == '__main__':
    try:
        main()
    except Exception as error:
        print(f'Collection2 stopped: {error}', file=sys.stderr)
        sys.exit(1)
