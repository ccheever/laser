"""Use the producer's scheme line and the original Rust warning formatter."""
from pathlib import Path
import json
from verify_vectors import literal

def generate(g):
    w=g.work
    lower=g.repo.parent/'vendor/contract/lower/foundation'
    data=(lower/'bytes.lsrk').read_text()
    rank=(lower/'warning_rank.lsrk').read_text()
    (w/'scheme.lsrk').write_text(data[:data.index('fn cl_decimal(')].replace('from "radix.lsrk" import base_padded\n','')+rank[rank.index('fn cl_place('):])
    (w/'summary.rs').write_text(Path(__file__).with_name('summary.rs').read_text())
    args=(w/'dev.args').read_text().splitlines()
    args[2]='summary.rs'
    args[4]='summary-ref'
    (w/'summary.args').write_text('\n'.join(args)+'\n')
    g.run(2,'compile_summary',['rustc','@summary.args'])
    output=g.run(2,'summary_lines',['./summary-ref'])
    tests=[Path(__file__).with_name('summary.in').read_text()]
    for line in output.splitlines():
        kind,items,costs,expected,*more=json.loads(line)
        data=bytearray()
        ends=[]
        for item in items:
            data.extend(item.encode())
            ends.append(len(data))
        code=f'pub fn test_cli_summary_{len(tests)}() -> bool:\n'
        for name,ty,rows in [('ends','u32',ends),('costs','u64',costs)]:
            code+=f'\tvar {name}: FixedArray[{ty},{max(1,len(rows))}]=fixed_new()\n'
            for i,v in enumerate(rows):code+=f'\t{name}[{i}]={v}\n'
        width=0
        if kind in (3,4) and expected:
            width=len(expected.split(': ',1)[1][:-1].encode())
        close=more[0] if more else ''
        tests.append(code+f'\treturn cli_check_summary(kind: {kind},width: {width},text: {literal(bytes(data))},ends: ends.as_slice().take({len(ends)}),costs: costs.as_slice().take({len(costs)}),close: {literal(close.encode())},expected: {literal(expected.encode())})\n')
    (w/'summary_test.lsrk').write_text('\n'.join(tests))
