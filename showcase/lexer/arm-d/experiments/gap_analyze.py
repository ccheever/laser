#!/usr/bin/env python3
"""Exact trace categories, debug attribution, and checked measurement summaries.

@ref LLP 0002.003#118-s4-the-route — distinguish counted work from inferred remedies.
Categories are descriptive instruction bins, not an additive causal cycle model.
"""
import collections
import hashlib
import json
import re
import statistics

import gap_count as g


def normalized(text):
    return re.sub(r'\s+', ' ', text).strip()


def load(name):
    blocks = json.loads((g.RAW / f'gap-{name}-blocks.json').read_text())
    weights = dict((int(a), int(b)) for a, b in (line.split() for line in (
        g.RAW / f'gap-{name}-counts.txt').read_text().splitlines()))
    for block in blocks:
        block['visits'] = weights[block['id']]
    return blocks


def category(text, private_frame=False):
    text = normalized(text)
    op, *rest = text.split(' ', 1)
    args = rest[0] if rest else ''
    if op.startswith(('ldr', 'str', 'ldp', 'stp', 'ldur', 'stur')):
        bases = 'x6' if private_frame else 'sp|x29'
        return 'private_memory' if re.search(r'\[('+bases+r')(?:,|\])', args) else 'other_memory'
    if op in ('mov', 'fmov') and '#' not in args:
        return 'register_copies'
    if op.startswith(('mov', 'adr')):
        return 'constants_pool_addresses'
    if op in ('bl', 'ret', 'blr'):
        return 'call_return'
    if (op in ('b', 'br', 'cbz', 'cbnz', 'tbz', 'tbnz', 'cmp', 'cmn', 'tst')
            or op.startswith(('b.', 'cset', 'csel', 'csinc', 'ccmp'))):
        return 'compare_branch'
    if op in ('add', 'adds', 'sub', 'subs', 'lsl', 'lsr', 'madd', 'mul', 'umaddl'):
        return 'arithmetic'
    return 'other_bit_normalization'


def region(ins, function):
    if function.startswith('_ir_'):
        return function[4:]
    if function != '_f_lex_spans':
        return function.lstrip('_')
    sites = ins.get('sites', [])
    if any(a == 'main.c' and 1513 <= b < 2303 for a, b in sites):
        return 'scan_line_inlined'
    if any(a == 'main.c' and 2303 <= b < 2996 for a, b in sites):
        return 'lex_spans_inlined'
    return 'debug_unattributed'


def classify(name):
    total = collections.Counter()
    functions = collections.defaultdict(collections.Counter)
    regions = collections.defaultdict(collections.Counter)
    mnemonics = collections.Counter()
    fixed = collections.Counter()
    calls = collections.Counter()
    for block in load(name):
        weight = block['visits']
        for ins in block['instructions']:
            text = normalized(ins['text'])
            cat = category(text, name in ('all-postopt', 'baseline', 'copies', 'newline'))
            total[cat] += weight
            functions[block['function']][cat] += weight
            regions[region(ins, block['function'])][cat] += weight
            mnemonics[text.split()[0]] += weight
            if re.match(r'lsr x\d+, x\d+, #(?:0x)?0$', text):
                fixed['zero_shift_copies'] += weight
            if text.startswith('bl '):
                calls[region(ins, block['function'])] += weight
            if ins.get('sites') and ins['sites'][0] == ['main.c', 53]:
                fixed['clang_index_check_source'] += weight
    total_count = sum(total.values())
    assert total_count == json.loads((g.RAW / f'gap-{name}-dynamic.json').read_text())['instructions']
    result = dict(total=dict(total), functions=dict(functions), regions=dict(regions),
                  mnemonics=dict(mnemonics), special=dict(fixed), calls_by_region=dict(calls))
    (g.RAW / f'gap-{name}-categories.json').write_text(json.dumps(result, indent=2)+'\n')
    return result


def private_roles():
    frames = json.loads((g.RAW / 'shape-all-base.json').read_text())['frames']
    roles = {}
    for f in frames:
        for h in f['homes']:
            roles[h['offset']] = ('inout_pointer_home' if h['indirect'] else
                                  'assigned_register_home' if h['reg'] is not None else 'other_local_home')
        for off in f['temporaries']:
            roles[off] = 'evaluation_slot'
        for off in range(f['frame'] + 8*len(f['homes']), min(f['results'] or f['temporaries']), 8):
            roles[off] = 'buffer_descriptor'
        for off in [*f['results'], f['link']]:
            roles[off] = 'result_link'
    totals, by_function = collections.Counter(), collections.defaultdict(collections.Counter)
    for b in load('all-postopt'):
        for ins in b['instructions']:
            text = normalized(ins['text'])
            match = re.search(r'\[x6(?:, #(0x[0-9a-f]+|\d+))?\]', text)
            if match and text.startswith(('ldr', 'str')):
                off = int(match[1] or '0', 0)
                role = roles.get(off, 'host_save' if off < 80 else 'other')
                totals[role] += b['visits']
                by_function[b['function']][role] += b['visits']
    assert sum(totals.values()) == classify('all-postopt')['total']['private_memory']
    return dict(total=dict(totals), functions=dict(by_function))


def local_address_slice(name):
    count, functions = 0, collections.Counter()
    for b in load(name):
        producers, arithmetic = {}, set()
        for j, ins in enumerate(b['instructions']):
            text = normalized(ins['text'])
            op = text.split()[0]
            memory = re.search(r'\[([^\]]*)\]', text)
            if memory:
                for reg in re.findall(r'\b[wx]\d+\b', memory[1]):
                    arithmetic.update(producers.get(reg.replace('w', 'x'), set()))
            first = re.match(r'\S+ ([wx]\d+)', text)
            if first and not (op.startswith(('str', 'stp', 'b.', 'cb', 'tb'))
                              or op in ('cmp', 'cmn', 'tst', 'ccmp', 'ccmn')):
                dst = first[1].replace('w', 'x')
                uses = [r.replace('w', 'x') for r in re.findall(r'\b[wx]\d+\b', text[first.end():])]
                if op in ('add', 'adds', 'sub', 'subs', 'lsl', 'lsr', 'madd', 'mul', 'mov'):
                    ancestors = set().union(*(producers.get(r, set()) for r in uses))
                    if op != 'mov':
                        ancestors.add(j)
                    producers[dst] = ancestors
                else:
                    producers[dst] = set()
                if op in ('ldp', 'ldpsw'):
                    second = re.match(r'\S+ [wx]\d+, ([wx]\d+)', text)
                    if second:
                        producers[second[1].replace('w', 'x')] = set()
        # A conservative one-block producer slice is an instruction budget,
        # not a statement that every arithmetic operation can be folded.
        value = len(arithmetic)*b['visits']
        count += value
        functions[b['function']] += value
    return dict(instructions=count, functions=dict(functions))


def hot_blocks(name):
    output = []
    blocks = load(name)
    functions = ['_ir_scan_line', '_ir_lex_spans'] if name == 'all-postopt' else ['_f_lex_spans']
    for function in functions:
        output.append(function)
        selected = sorted((b for b in blocks if b['function'] == function),
                          key=lambda b: -b['visits']*len(b['instructions']))[:25]
        for b in selected:
            output.append(f"block={b['id']} visits={b['visits']} words={len(b['instructions'])} "
                          f"instructions={b['visits']*len(b['instructions'])}")
            for ins in b['instructions']:
                output.append(f"  {ins['labels']} {normalized(ins['text'])} sites={ins.get('sites')}")
    (g.RAW / f'gap-{name}-hot.txt').write_text('\n'.join(output)+'\n')


def timing():
    result = {}
    for session in (1, 2):
        path = g.RAW / f'gap-timing-{session}.jsonl'
        if not path.exists():
            continue
        groups = collections.defaultdict(list)
        rows = [json.loads(line) for line in path.read_text().splitlines()]
        for row in rows:
            assert row.get('official') is False and 'error' not in row
            assert (row['bytes_consumed'], row['tokens'], row['refusals']) == (1451061, 259741, 0)
            name = row['binary'].split('/')[-1]
            groups[name].append(row['ns_median']/1e6)
        assert len(rows) == 90 and all(len(v) == 9 for v in groups.values())
        result[str(session)] = {name: dict(ms=statistics.median(v), minimum=min(v), maximum=max(v))
                                for name, v in groups.items()}
    return result


def cycles():
    result = {}
    for session in (1, 2):
        path = g.RAW / f'gap-cycles-{session}.jsonl'
        if not path.exists():
            continue
        groups = collections.defaultdict(list)
        for line in path.read_text().splitlines():
            row = json.loads(line)
            assert row.get('official') is False and 'error' not in row
            assert (row['consumed'], row['tokens'], row['refusals']) == (1451061, 259741, 0)
            binary = g.RAW / 'bins' / row['binary'].split('/')[-1]
            assert row['executableSha256'] == hashlib.sha256(binary.read_bytes()).hexdigest()
            groups[binary.name].append(row)
        assert len(groups) == 6 and all(len(v) == 9 for v in groups.values())
        result[str(session)] = {}
        for name, rows in groups.items():
            software = json.loads((g.RAW / f'{name}-dynamic.json').read_text())['instructions']
            med = lambda fn: statistics.median(fn(r) for r in rows)
            result[str(session)][name] = dict(
                ns=med(lambda r: r['elapsed_ns']/r['iterations']),
                instructions=med(lambda r: r['instructions']/r['iterations']),
                cycles=med(lambda r: r['cycles']/r['iterations']),
                ipc=med(lambda r: r['instructions']/r['cycles']),
                software_ipc=med(lambda r: software*r['iterations']/r['cycles']),
                effective_ghz=med(lambda r: r['cycles']/r['elapsed_ns']),
                software_difference_pct=med(lambda r: 100*(r['instructions']/r['iterations']/software-1)))
    return result


def ablations():
    result = {}
    for session in (1, 2):
        times, accounts = collections.defaultdict(list), collections.defaultdict(list)
        for line in (g.RAW / f'gap-ablation-timing-{session}.jsonl').read_text().splitlines():
            row = json.loads(line)
            assert row['official'] is False and 'error' not in row
            assert (row['bytes_consumed'], row['tokens'], row['refusals']) == (1451061, 259741, 0)
            times[row['binary'].split('/')[-1]].append(row['ns_median']/1e6)
        for line in (g.RAW / f'gap-ablation-cycles-{session}.jsonl').read_text().splitlines():
            row = json.loads(line)
            assert row['official'] is False and row['cycles'] > 0
            assert (row['consumed'], row['tokens'], row['refusals']) == (1451061, 259741, 0)
            name = row['binary'].split('/')[-1]
            assert row['executableSha256'] == hashlib.sha256((g.RAW / 'bins' / name).read_bytes()).hexdigest()
            accounts[name].append(row)
        assert len(times) == 5 and all(len(v) == 9 for v in times.values())
        assert len(accounts) == 4 and all(len(v) == 9 for v in accounts.values())
        result[str(session)] = {}
        for name, values in times.items():
            summary = dict(ms=statistics.median(values), minimum=min(values), maximum=max(values))
            if name in accounts:
                rows = accounts[name]
                summary.update(cycles=statistics.median(r['cycles']/r['iterations'] for r in rows),
                               instructions=statistics.median(r['instructions']/r['iterations'] for r in rows),
                               ipc=statistics.median(r['instructions']/r['cycles'] for r in rows))
            result[str(session)][name] = summary
    return result


def main():
    result = {name: classify(name) for name in ('arm-c', 'all-postopt', 'walker', 'O1', 'noinline', 'baseline', 'copies', 'newline')}
    for name in ('all-postopt', 'arm-c'):
        hot_blocks(name)
    a, c = result['all-postopt']['total'], result['arm-c']['total']
    gap = sum(a.values()) - sum(c.values())
    result['difference'] = {k: dict(instructions=a[k]-c[k], share_pct=100*(a[k]-c[k])/gap)
                            for k in a}
    result['private_roles'] = private_roles()
    result['address_slices'] = {name: local_address_slice(name) for name in ('all-postopt', 'arm-c')}
    addr = result['address_slices']
    difference = addr['all-postopt']['instructions'] - addr['arm-c']['instructions']
    result['difference']['address_arithmetic'] = dict(instructions=difference, share_pct=100*difference/gap)
    remainder = result['difference']['arithmetic']['instructions'] - difference
    result['difference']['other_arithmetic'] = dict(instructions=remainder, share_pct=100*remainder/gap)
    result['arithmetic_total'] = result['difference'].pop('arithmetic')
    assert sum(v['instructions'] for v in result['difference'].values()) == gap
    result['timings'] = timing()
    result['cycles'] = cycles()
    result['ablations'] = ablations()
    result['bindings'] = {p.name: hashlib.sha256(p.read_bytes()).hexdigest() for p in (
        g.RAW / 'bins').iterdir() if p.name.startswith('gap-') or p.name in (
            'arm-b', 'arm-c', 'arm-d-proved', 'shape-all-postopt', 'vector-c-scalar')}
    for label in ('final', 'copies', 'newline'):
        for name, digest in json.loads((g.RAW / f'shape-gap-{label}-equal.json').read_text()).items():
            assert result['bindings'][name] == digest
    result['input_sha256'] = hashlib.sha256((g.ROOT / 'showcase/lexer/bench/raw/dev-accepted.cat').read_bytes()).hexdigest()
    (g.RAW / 'gap-results.json').write_text(json.dumps(result, indent=2)+'\n')
    print('Gap:', gap)
    print(json.dumps(result['difference'], indent=2))
    print('Timings:', json.dumps(result['timings'], indent=2))
    print('Cycles:', json.dumps(result['cycles'], indent=2))


if __name__ == '__main__':
    main()
