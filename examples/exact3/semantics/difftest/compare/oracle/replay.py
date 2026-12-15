from pathlib import Path
import sys

def literal(raw):
    return 'b"'+''.join('\\x%02x'%i for i in raw)+'"'

def shrink():
    tests = [Path('oracle/shrink_replay.lsrk').read_text()]
    for i,raw in enumerate(Path('oracle/shrink.hex').read_text().splitlines()):
        tests.append(f'pub fn test_dt_shrink_{i}() -> u32:\n\treturn dt_shrink_trace({literal(bytes.fromhex(raw))})')
    return '\n'.join(tests)

if __name__=='__main__':
    name = sys.argv[1]
    print(Path(name+'.lsrk').read_text())
    print(globals()[name]())
