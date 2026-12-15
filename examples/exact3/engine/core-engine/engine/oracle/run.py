"""Lifecycle vectors from the public Rust entry points at the source pin."""
import json
from pathlib import Path
import shutil
import struct
import sys
import check as c
import join
from sides import literal
from stack import boolean, driver

base = Path('engine/oracle')
source = join.stack + join.join('engine/lib', 'engine/lifecycle')


def harvest():
    build = c.run('cargo', 'test', '--offline', '--locked', '-p', 'exact-core-engine',
                  '--lib', '--no-run', '--message-format=json', cwd=c.rust)
    (c.scratch / 'libraries.jsonl').write_text(build)
    src = c.scratch / 'capture.rs'
    shutil.copy(base / 'capture.rs', src)
    return driver(c, src)


def suite(text):
    cases = list(map(json.loads, text.splitlines()))
    tests = '\n' + (base / 'test.lsrk').read_text()
    tests += '\n@export_abi\nfn test_ce_activities() -> bool:\n\tfacets fuel\n'
    data = bytearray()
    for kind, *args in cases:
        if kind == 'life':
            data.extend(struct.pack('<12I', *args))
        elif kind == 'selection':
            mask, edits, routes = args
            a, b = boolean(bool(mask & 1)), boolean(bool(mask & 2))
            tests += f'\tif ce_edits(regions:{a},routes:{b})!={boolean(edits)}: return false\n'
            tests += f'\tif ce_routes({b})!={boolean(routes)}: return false\n'
        else:
            assert kind == 'retire' and args[0][-2:] == [True, True] and args[1] == 7
    tests += f'\treturn ce_life_trace({literal(data)})\n'
    return tests


def mutations():
    return [
        ('regions', 'return regions or routes', 'return regions and routes'),
        ('router', 'return routes\n', 'return not routes\n'),
        ('tab selection', 'properties&allow', 'properties|allow'),
        ('retirement detaches', 'previous==1 and session', 'previous==1 and not session'),
        ('poll yield', 'return 6\n', 'return 5\n'),
        ('captured', 'if captured and shown:', 'if captured and not shown:'),
        ('nested submit', 'if nested_submit: return 3', 'if nested_submit: return 8'),
        ('fence', 'not has_top or want!=top','has_top or want!=top'),
        ('admission', 'activity==1 and q[1]==0', 'activity==1 and q[1]!=0'),
        ('duplicate', 'if q[0]==activity: return 0', 'if q[0]==activity: return 256'),
        ('suspension', 'if q[0]!=0: return 3', 'if q[0]==0: return 3'),
        ('limit', 'if q[2]==16: return 4', 'if q[2]==15: return 4'),
        ('invalid sample', 'if not valid: return 5', 'if not valid: return 4'),
        ('events ahead', 'q[at+3]=pending-q[3]', 'q[at+3]=0'),
        ('dequeue', 'q[4+i]=q[8+i]', 'q[4+i]=q[4+i]'),
        ('progress', 'pending<as_u32(prior)', 'pending<=as_u32(prior)'),
        ('wake owner', 'return present and owner_gone', 'return present and not owner_gone'),
        ('scheduled', 'if not scheduled or', 'if scheduled or'),
        ('commit refusal', 'not accepted and not commit_refused', 'not accepted or not commit_refused'),
    ]


def main():
    text = (base / 'cases.jsonl').read_text()
    tests = suite(text)
    if sys.argv[1:] == ['vectors']:
        src = c.scratch / 'life_cases.lsrk'
        src.write_text(source + tests)
        print(c.run(c.laser, 'test', src), end='')
        return
    c.source_check()
    assert harvest() == text
    c.build('lifecycle', source)
    entry = c.replay('lifecycle', source, tests, mutations())
    entry.update(operations=119, selections=4, retirement='observed public trace and private order tests')
    entry['commands'] += ['cargo test --offline --locked -p exact-core-engine --lib --no-run --message-format=json',
                          'rustc --edition=2021 engine/oracle/capture.rs against the reported artifacts']
    c.report['passed'] = True


if __name__ == '__main__':
    try:
        main()
    finally:
        if not sys.argv[1:]:
            Path('engine/evidence.json').write_text(json.dumps(c.report, indent=2)+'\n')
