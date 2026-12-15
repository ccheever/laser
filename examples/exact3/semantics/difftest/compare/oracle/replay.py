from pathlib import Path
import sys

def literal(raw):
    return 'b"'+''.join('\\x%02x'%i for i in raw)+'"'

def shrink():
    tests = [Path('oracle/shrink_replay.lsrk').read_text()]
    for i,raw in enumerate(Path('oracle/shrink.hex').read_text().splitlines()):
        tests.append(f'pub fn test_dt_shrink_{i}() -> u32:\n\treturn dt_shrink_trace({literal(bytes.fromhex(raw))})')
    return '\n'.join(tests)

def compare():
    tests = [Path('oracle/compare_replay.lsrk').read_text()]
    def lines(s):
        return [bytes.fromhex(t) for t in s.split(':')[1:]]
    def sizes(xs):
        return literal(bytes(map(len,xs)))
    for i,raw in enumerate(Path('oracle/compare.hex').read_text().splitlines()):
        kind,*fields=raw.split('\t')
        if kind=='C':
            r,l,tag,at,reason,flat,starts,omitted=fields
            r,l,flat=lines(r),lines(l),lines(flat)
            call='dt_cmp_example('+', '.join([
                'rust: '+literal(b''.join(r)), 'lean: '+literal(b''.join(l)),
                'r: '+sizes(r), 'l: '+sizes(l), 'starts: '+literal(bytes.fromhex(starts)),
                'omitted: '+literal(omitted.encode()), 'tag: '+tag, 'at: '+at,
                'reason: '+literal(bytes.fromhex(reason)), 'flat: '+literal(b''.join(flat)),
                'sizes: '+sizes(flat)])+')'
        else:
            assert kind=='P'
            line,seed,projection=fields
            line=literal(bytes.fromhex(line))
            expected=literal(b''.join(lines(projection)))
            drop=str(not lines(projection)).lower()
            call=f'dt_cmp_project(line: {line}, expected: {expected}, drop_line: {drop}, seed: {seed})'
        tests.append(f'pub fn test_dt_cmp_{i}() -> u32:\n\treturn {call}')
    return '\n'.join(tests)

if __name__=='__main__':
    from stage import production
    name = sys.argv[1]
    print(production(name,Path(sys.argv[2])))
    print(globals()[name]())
