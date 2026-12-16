"""Use the published production K. Only fixtures are generated here."""
from adapter import list_directory
from corpus import inputs, digest
from frames import batches, keyed, suite
from fault_check import program as fixture
from schema import imported_owner
from trace import join


def plans_code(plans):
    with list_directory():
        from source import source
        from traces import replay
        code = source()
        trace = replay(plans).replace('cp_lists_trace', 'cp_window_cases_plan')
        return code + trace


def replay(portable):
    cases, plans, queries = inputs()
    with list_directory():
        from traces import calls
        replies = sum(1 for p in plans for _ in calls(p))
    eager = {p for name, row in cases['default'].items()
             if name.startswith('eager_lists::') for p in row['plans']}
    portable('plans', plans_code(plans), plans=len(plans), eager_plans=len(eager), replies=replies)
    blocks = batches(queries)
    raw = list(keyed())
    blocks.extend(block for block, _, _ in raw)
    calls = sum(n for _, _, n in raw)
    portable('windows', imported_owner(join()) + suite(blocks), queries=len(queries)+calls,
             projected_queries=len(queries), keyed_queries=calls,
             keyed_nonzero_gap=sum(n for _, gap, n in raw if gap),
             distinct_projected=len({(args, reply) for _, args, reply in queries}),
             largest=max(args[2] for _, args, _ in queries))


def comparator(work, run, laser, records, review=False):
    code = fixture(fast=review)
    path = 'verify_fixture.lsrk'
    (work / path).write_text(code)
    run(2, laser, 'test', path, '--json', '--pilot-fuel', '200000000',
        '--native-timeout-ms', '3600000', log='comparator.json', comparator=True)
    assert records[-1]['tests'] == (23 if review else 34)
    raw = imported_owner(join()) + suite([list(keyed())[3][0]])
    refuse(work, run, laser, records, [
        ('gap_sign', raw, 'total-f64_from_bits(s.gap)', 'total+f64_from_bits(s.gap)'),
        ('hash_checked', raw, '*%16777619', '*16777619'),
        ('pin_miss', raw, 'if present==0: return as_u64(CP_MISS)',
         'if present<=1: return as_u64(CP_MISS)'),
        ('no_compare', fixture(fast=True), 'if msg[i]!=data.read_u64_le(pos): return step*10+4+i',
         'if false: return step*10+4+i'),
    ])


def mutations(work, run, laser, records):
    cases, plans, queries = inputs()
    eager = {p for name, row in cases['default'].items()
             if name.startswith('eager_lists::') for p in row['plans']}
    witness = plans_code([p for p in plans if digest(p) in eager])
    small = [q for q in queries if q[1][0] <= 1024]
    geometry = imported_owner(join()) + suite(batches(small))
    faults = [
        ('eager_refusal', witness, '\n\t\treturn 12\n\tif parent==port', '\n\t\treturn 0\n\tif parent==port'),
        ('eager_acceptance', witness, 'if cp_lists_eager_height(d:,s:,id:): return 0',
         'if cp_lists_eager_height(d:,s:,id:): return 12'),
        ('basis', witness, 'product%10000!=0', 'product%10000==0'),
        ('zero', geometry, 'if s.zeros==0: return ranges.push(band)', 'if s.zeros>=0: return ranges.push(band)'),
        ('endpoint', geometry, 'offset: end, inclusive: true', 'offset: end, inclusive: false'),
        ('work', geometry, 's.entries+=2\n\tlet maximum=cp_index_max', 's.entries+=1\n\tlet maximum=cp_index_max'),
        ('overscan', geometry, 'msg[2]=overscan', 'msg[2]=visible'),
        ('clamp', geometry, 'cp_index_lo(a: raw, b: maximum), b: 0.0)', 'cp_index_hi(a: raw, b: maximum), b: 0.0)'),
        ('segment', geometry, 'msg[0]=ranges.at(i)', 'msg[0]=ranges.at(0)'),
        ('status', geometry, 'not cp_index_finite(raw) or cp_index_port_status(viewport)!=0: return 2\n\tlet total=cp_size_index_total_height(edit s:, nodes:)\n\t// The clamp',
         'not cp_index_finite(raw) or cp_index_port_status(viewport)!=0: return 0\n\tlet total=cp_size_index_total_height(edit s:, nodes:)\n\t// The clamp')
    ]
    refuse(work, run, laser, records, faults)


def refuse(work, run, laser, records, faults):
    for name, program, needle, replacement in faults:
        assert program.count(needle) == 1, (name, program.count(needle))
        path = 'fault_' + name + '.lsrk'
        (work / path).write_text(program.replace(needle, replacement))
        run(2, laser, 'test', path, '--json', '--pilot-fuel', '200000000',
            '--native-timeout-ms', '3600000', log=name+'.json', expect=1, mutation=name)
        assert records[-1]['failed'] > 0
        records[-1]['mutation_refused'] = True
