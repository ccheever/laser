#!/usr/bin/env python3
"""Read preserved xctrace XML; never modify collection evidence.

@ref LLP 0002.003#36-benchmark-discipline — normalize within each recording.
"""
import bisect
from collections import Counter, defaultdict
import json
from pathlib import Path
import re
import shlex
import statistics
import sys
import xml.etree.ElementTree as ET

HERE = Path(__file__).resolve().parent


def resolved(element, ids):
    while element is not None and 'ref' in element.attrib:
        element = ids[element.get('ref')]
    return element


def symbols(image):
    result = {}
    for line in (HERE / (image + '-symbols.txt')).read_text().splitlines():
        match = re.fullmatch(r'([0-9a-f]+) [tT] (\S+)', line)
        if match:
            address, name = match.groups()
            address = int(address, 16)
            if address not in result or name.startswith(('_ir_', '_f_')):
                result[address] = name
    return sorted(result), result


def analyze(directory):
    output = []
    completed = [json.loads(x) for x in (directory / 'completed.jsonl').read_text().splitlines()]
    for run in completed:
        stem = run['run']
        toc = ET.parse(directory / (stem + '.toc.xml')).getroot()
        pid = toc.find('./run/info/target/process').get('pid')
        table = toc.find('./run/data/table[@schema="counters-profile"]')
        events = shlex.split(table.get('pmc-events'))
        group = next(p['name'] for p in json.loads((HERE / 'plans.json').read_text())
                     if stem.startswith('r1-' + p['name'] + '-') or stem.startswith('r2-' + p['name'] + '-'))
        image = stem.split('-' + group + '-', 1)[1]
        xml = next(x['path'] for x in run['exports'] if x['schema'] == 'counters-profile')
        root = ET.parse(directory / xml).getroot()
        ids = {e.get('id'): e for e in root.iter() if e.get('id') is not None}
        addresses, names = symbols(image)
        sums = [0] * len(events)
        by_function = defaultdict(lambda: [0] * len(events))
        by_pc = defaultdict(lambda: [0] * len(events))
        samples = Counter()
        core_counts = Counter()
        time_counts = Counter()
        per_sample_cycles = []
        per_sample_instructions = []
        for row in root.findall('.//row'):
            cols = list(row)
            process = resolved(cols[2], ids)
            if process.tag != 'process':
                continue
            target_pid = resolved(process.find('pid'), ids)
            if target_pid is None or target_pid.text != pid:
                continue
            counters = resolved(cols[7], ids)
            if counters.tag != 'pmc-events':
                samples['without-counters'] += 1
                continue
            values = list(map(int, counters.text.split()))
            assert len(values) == len(events), (stem, values, events)
            assert min(values) >= 0
            samples['with-counters'] += 1
            core = resolved(cols[3], ids)
            core_counts[core.get('fmt', core.tag)] += 1
            t = resolved(cols[0], ids).text
            time_counts[t] += 1
            for i, value in enumerate(values):
                sums[i] += value
            per_sample_cycles.append(values[0])
            per_sample_instructions.append(values[1])
            stack = resolved(cols[5], ids)
            function = '[no-stack]'
            pc = None
            if stack.tag == 'tagged-backtrace' and len(stack):
                frame = resolved(stack[0], ids)
                binary = resolved(frame.find('binary'), ids)
                function = frame.get('name', '[unknown]')
                if binary is not None and binary.get('name') == image:
                    pc = (int(frame.get('addr'), 16) & ~3) - int(binary.get('load-addr'), 16) + 0x100000000
                    pos = bisect.bisect_right(addresses, pc) - 1
                    if pos >= 0:
                        function = names[addresses[pos]]
                elif binary is not None:
                    function = binary.get('name') + ':' + function
            for i, value in enumerate(values):
                by_function[function][i] += value
                if pc is not None:
                    by_pc[pc][i] += value
        row = dict(run=stem, image=image, group=group, events=events,
                   samples=dict(samples), cores=dict(core_counts),
                   duplicate_counter_timestamps=sum(v-1 for v in time_counts.values()),
                   totals=dict(zip(events, sums)),
                   per_call={e: v / run['workload']['iterations'] for e, v in zip(events, sums)},
                   process_accounting=run['workload'],
                   cycle_coverage=sums[0] / run['workload']['cycles'],
                   instruction_coverage=sums[1] / run['workload']['instructions'],
                   sample_cycles_median=statistics.median(per_sample_cycles),
                   sample_instructions_median=statistics.median(per_sample_instructions),
                   functions={f: dict(zip(events, vals)) for f, vals in by_function.items()},
                   pcs={hex(pc): dict(zip(events, vals)) for pc, vals in by_pc.items()})
        assert sum(x['Cycles'] for x in row['functions'].values()) == sums[0]
        output.append(row)
    return output


def main():
    directory = Path(sys.argv[1]) if len(sys.argv) > 1 else HERE / 'collected'
    out = Path(sys.argv[2]) if len(sys.argv) > 2 else HERE / 'analysis-r1.json'
    rows = analyze(directory)
    with out.open('x') as stream:
        json.dump(rows, stream, indent=2)
        stream.write('\n')
    for row in rows:
        v = row['per_call']
        print(row['run'], 'samples', row['samples']['with-counters'],
              'coverage', round(row['instruction_coverage'], 4),
              'Mcycles', round(v['Cycles']/1e6, 3), 'Minstr', round(v['Instructions']/1e6, 3),
              'IPC', round(v['Instructions']/v['Cycles'], 3),
              {e: round(x, 1) for e, x in v.items() if e not in ('Cycles', 'Instructions')})


if __name__ == '__main__':
    main()
