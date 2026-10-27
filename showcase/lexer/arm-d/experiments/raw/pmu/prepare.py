#!/usr/bin/env python3
"""Construct explicit manual templates from the installed Apple template.

@ref LLP 0002.003#36-benchmark-discipline — pinned ordinary binaries, never software-probed binaries.
This preparer refuses existing outputs; collect.sh is the no-input handoff.
"""
import base64
import copy
import hashlib
import json
from pathlib import Path
import plistlib
import subprocess

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[5]
BASE = ROOT / 'showcase/lexer/arm-d/experiments/raw/regstate'
STOCK = Path('/Applications/Xcode.app/Contents/Applications/Instruments.app/Contents/Resources/templates/CPU Counters.tracetemplate')
NAMES = ['arm-c', 'tables-scavenge', 'ranges-predicates', 'parity-ranges']
GROUPS = [
    ('branches', ['BRANCH_MISPRED_NONSPEC', 'BRANCH_COND_MISPRED_NONSPEC', 'BRANCH_INDIR_MISPRED_NONSPEC']),
    ('indirect', ['BRANCH_BR_INDIR_MISPRED_NONSPEC', 'BRANCH_CALL_INDIR_MISPRED_NONSPEC', 'BRANCH_RET_INDIR_MISPRED_NONSPEC']),
    ('data', ['L1D_CACHE_MISS_LD_NONSPEC', 'L1D_CACHE_MISS_ST_NONSPEC', 'ST_MEM_ORDER_VIOL_LD_NONSPEC']),
    ('fetch', ['L1I_CACHE_MISS_DEMAND', 'MAP_DISPATCH_BUBBLE_IC', 'MAP_DISPATCH_BUBBLE_ITLB', 'FETCH_RESTART']),
    ('dispatch', ['MAP_STALL', 'MAP_STALL_DISPATCH', 'MAP_STALL_NONRECOVERY', 'MAP_DISPATCH_BUBBLE']),
    ('load-wait', ['LDST_UNIT_OLD_L1D_CACHE_MISS', 'LDST_UNIT_WAITING_OLD_L1D_CACHE_MISS', 'LD_UNIT_WAITING_YOUNG_L1D_CACHE_MISS']),
    ('schedule', ['ARM_STALL_FRONTEND', 'ARM_STALL_BACKEND', 'SCHEDULE_EMPTY', 'SCHEDULE_UOP_ANY']),
    ('pmi-branches', ['BRANCH_MISPRED_NONSPEC', 'BRANCH_COND_MISPRED_NONSPEC', 'BRANCH_INDIR_MISPRED_NONSPEC']),
]


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def write_json(path, value):
    with path.open('x') as stream:
        json.dump(value, stream, indent=2)
        stream.write('\n')


def encoded_event(name):
    # Matches NSKeyedArchiver output of the installed XRCountersSetupEventOrFormula.
    uid = plistlib.UID
    fields = {'$class': uid(3), '_formulaEvaluator': uid(0), '_formulaText': uid(0),
              '_explanation': uid(0), '_mnemonic': uid(2), '_beingEdited': False,
              '_displayName': uid(0), '_aliasOrMnemonic': uid(2)}
    archive = {'$version': 100000, '$archiver': 'NSKeyedArchiver', '$top': {'root': uid(1)},
               '$objects': ['$null', fields, name, {'$classname': 'XRCountersSetupEventOrFormula',
                    '$classes': ['XRCountersSetupEventOrFormula', 'NSObject']}]}
    return base64.b64encode(plistlib.dumps(archive, fmt=plistlib.FMT_BINARY, sort_keys=False)).decode()


def main():
    templates = HERE / 'templates'
    templates.mkdir()
    stock = plistlib.loads(STOCK.read_bytes())
    index = next(i for i, value in enumerate(stock['$objects'])
                 if isinstance(value, bytes) and b'configurationType' in value)
    plans = []
    for name, events in GROUPS:
        plan = {'name': name, 'events': ['Cycles', 'Instructions'] + events,
                'trigger': 'pmi' if name == 'pmi-branches' else 'time'}
        options = json.loads(stock['$objects'][index])
        options.update(configurationType={'manual': {}}, countingLevel='EL0',
                       selectedCountingMode=None, selectedCountingModeDisplayName=None,
                       allEventsAndFormulas=[encoded_event(n) for n in plan['events']],
                       sampleByTime=plan['trigger'] == 'time',
                       pmiEventAliasOrMnemonic='BRANCH_MISPRED_NONSPEC' if plan['trigger'] == 'pmi' else '',
                       pmiThreshold=16384, useHighFrequencyForManualMode=False,
                       useDebuggingInformation=False)
        template = copy.deepcopy(stock)
        template['$objects'][index] = json.dumps(options).encode()
        with (templates / (name + '.tracetemplate')).open('xb') as stream:
            stream.write(plistlib.dumps(template, fmt=plistlib.FMT_BINARY, sort_keys=False))
        write_json(templates / (name + '.options.json'), {'CPU Counters': options})
        plans.append(plan)
    write_json(HERE / 'plans.json', plans)
    images = {name: str((BASE / 'bins' / name).relative_to(ROOT)) for name in NAMES}
    input_path = ROOT / 'showcase/lexer/bench/raw/dev-accepted.cat'
    checked = json.loads((BASE / 'checked.json').read_text())
    for name in NAMES:
        assert digest(BASE / 'bins' / name) == checked[name], name
    files = [ROOT / path for path in images.values()] + [input_path, STOCK, HERE / 'collect.py',
             HERE / 'collect.sh', HERE / 'plans.json'] + sorted(templates.glob('*.tracetemplate'))
    pins = {'status': 'UNPROVED; manifest only; no receipt', 'input': str(input_path.relative_to(ROOT)),
            'images': images, 'files': {str(p.relative_to(ROOT)) if p.is_relative_to(ROOT) else str(p):
                                     digest(p) for p in files}}
    write_json(HERE / 'pins.json', pins)
    with (HERE / 'SHA256SUMS').open('x') as stream:
        for path, sha in pins['files'].items():
            stream.write(f'{sha}  {path}\n')
    rows = []
    for name, path in images.items():
        paths = list(dict.fromkeys([images['arm-c'], path]))
        output = f'showcase/lexer/arm-d/experiments/raw/pmu/studio-a-{name}.jsonl'
        rows.append({'name': name, 'sha256': pins['files'][path], 'status': 'unchanged baseline',
                     'command': f'test ! -e {output} && test ! -L {output} && ' +
                     'node showcase/lexer/bench/run.mjs ' + ' '.join(paths) +
                     ' --input ' + pins['input'] + ' --rounds 9 --iters 50 --warmup 5 --out ' +
                     output})
    write_json(HERE / 'binaries.json', rows)
    candidates = []
    selected = {event for plan in plans for event in plan['events']}
    for path in sorted(Path('/usr/share/kpep').glob('*.plist')):
        data = plistlib.loads(path.read_bytes())
        if data['name'] != 'as12':
            continue
        cpu = data['system']['cpu']
        events = {name: {'mnemonic': cpu['aliases'].get(name, name),
                        **cpu['events'][cpu['aliases'].get(name, name)]} for name in sorted(selected)}
        candidates.append({'path': str(path), 'sha256': digest(path), 'name': data['name'], 'events': events})
    write_json(HERE / 'candidate-events.json', {'status': 'database inventory; active CPU family unverified in sandbox',
                                             'databases': candidates})
    for name in NAMES:
        for suffix, args in [('symbols.txt', ['xcrun', 'nm', '-an']),
                             ('disassembly.txt', ['xcrun', 'otool', '-tvV'])]:
            with (HERE / f'{name}-{suffix}').open('x') as stream:
                subprocess.run(args + [str(BASE / 'bins' / name)], check=True, stdout=stream)
    print(f'{len(plans)} templates, {len(selected)} named events, {len(images)} pinned images')


if __name__ == '__main__':
    main()
