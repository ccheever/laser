import esm
import entry
from pathlib import Path


def literal(s):
    return 'b"'+''.join(chr(x) if 32<=x<127 and x not in (34,92) else f'\\x{x:02x}' for x in bytes.fromhex(s))+'"'


def cases():
    tests=[]
    for i,row in enumerate(Path('oracle/count.tsv').read_text().splitlines()):
        op,k,data,want=row.split('\t')
        if op=='read':
            call=f'web_data_count_read(name: {literal(k)}, src: {literal(data)})'
        else:
            call=f'web_data_count_run(unit: {k}, text: {literal(data)})'
        tests.append(f'pub fn test_web_data_count_{i}() -> bool:\n\treturn {call}=={want}')
    return '\n'.join(tests)+'\n'+entry.tests(literal)+esm.tests(literal)+entry.argument_tests(literal)+Path('oracle/private.lsrk').read_text()
