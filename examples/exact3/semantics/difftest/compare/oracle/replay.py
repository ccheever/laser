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

def property_corpus():
    tests = [Path('oracle/property_corpus_replay.lsrk').read_text()]
    for i,raw in enumerate(Path('oracle/property_corpus.hex').read_text().splitlines()):
        kind,*fields=raw.split('\t')
        def val(s):
            return literal(bytes.fromhex(s))
        if kind=='P':
            src,path,corpus=fields
            call=f'dt_sidecar_path_vector(file: {val(src)}, expected: {val(path)}, corpus: {str(corpus=="1").lower()})'
        else:
            assert kind=='D'
            src,expected,refused,errors,failures,checked,announce,status,index,rows=fields
            parts=['source: '+val(src)]
            for raw_lines,a,b in [(expected,'expect_text','expect_size'),(refused,'reject_text','reject_size'),
                                  (errors,'messages','msg_size'),(failures,'failures','fail_size')]:
                values=[bytes.fromhex(s) for s in raw_lines.split(':')[1:]]
                parts.extend([a+': '+literal(b''.join(values)),b+': '+literal(bytes(map(len,values)))])
            parts.extend(['checked: '+checked,'announce: '+str(announce=='1').lower(),
                          'status: '+status,'index: '+index,'printed: '+val(rows[1:])])
            call='dt_sidecar_vector('+', '.join(parts)+')'
        tests.append(f'pub fn test_dt_sidecar_{i}() -> u32:\n\treturn {call}')
    return '\n'.join(tests)

def gate():
    tests = [Path('oracle/gate_replay.lsrk').read_text()]
    for i,raw in enumerate(Path('oracle/gate.hex').read_text().splitlines()):
        kind,*fields=raw.split('\t')
        def val(s):
            return literal(bytes.fromhex(s))
        if kind in ('P','I'):
            index,path=fields
            call=f'dt_gate_test_path(index: {index}, program: {str(kind=="P").lower()}, path: {val(path)})'
        elif kind=='H':
            data,checksum=fields
            call=f'dt_gate_test_digest(data: {val(data)}, want: {literal(checksum.encode())})'
        elif kind=='O':
            names,want=fields
            items=[bytes.fromhex(k) for k in names.split(':')[1:]]
            packed=literal(b''.join(items))
            sizes=literal(bytes(map(len,items)))
            call=f'dt_gate_test_order(names: {packed}, sizes: {sizes}, want: {val(want[1:])})'
        elif kind=='F':
            name,data,present,want=fields
            call=f'dt_gate_test_frame(name: {val(name)}, data: {val(data)}, present: {str(present=="1").lower()}, want: {val(want)})'
        else:
            assert kind=='M'
            argc,arg,mode=fields
            call=f'dt_gate_mode(argc: {argc}, arg: {val(arg)})^{mode}'
        tests.append(f'pub fn test_dt_gate_{i}() -> u32:\n\treturn {call}')
    return '\n'.join(tests)

def batch():
    tests=[Path('oracle/batch_replay.lsrk').read_text()]
    for i,raw in enumerate(Path('oracle/batch.hex').read_text().splitlines()):
        fields=raw.split('\t')
        args=['env','count','batch','cores','jobs','batches','workers','tag','index','label','name']
        cells=[literal(bytes.fromhex(f)) if j in [0,7,9,10] else f for j,f in enumerate(fields)]
        call=', '.join(key+': '+val for key,val in zip(args,cells))
        tests.append(f'pub fn test_dt_batch_{i}() -> u32:\n\treturn dt_batch_test({call})')
    return '\n'.join(tests)

def corpus():
    tests=[Path('oracle/corpus_replay.lsrk').read_text(),Path('oracle/directory_replay.lsrk').read_text()]
    for i,raw in enumerate(Path('oracle/corpus.hex').read_text().splitlines()):
        kind,*fields=raw.split('\t')
        def val(s):
            return literal(bytes.fromhex(s))
        def flag(x):
            return str(x=='1').lower()
        if kind=='F':
            path,explicit,child=fields
            call=f'dt_corpus_test_path(path: {val(path)}, explicit: {explicit}, child: {child})'
        else:
            assert kind=='S'
            raw_lines,compiled,raw_names,source,flags,stored,already,panels,views=fields
            lines=[bytes.fromhex(t) for t in raw_lines.split(':')[1:]]
            names=[bytes.fromhex(t) for t in raw_names.split(':')[1:]]
            first=next((k for k,l in enumerate(lines) if l.startswith(b'== ')),len(lines))
            call='dt_corpus_vector('+', '.join([
                'text: '+literal(b''.join(lines)), 'sizes: '+literal(bytes(map(len,lines))),
                'first: '+str(first), 'compiled: '+flag(compiled),
                'names: '+literal(b''.join(names)), 'lengths: '+literal(bytes(map(len,names))),
                'source: '+val(source), 'flags: '+val(flags), 'stored: '+flag(stored),
                'already: '+flag(already),'panels: '+flag(panels),'views: '+val(views)])+')'
        tests.append(f'pub fn test_dt_corpus_{i}() -> u32:\n\treturn {call}')
    return '\n'.join(tests)

def record():
    tests=[Path('oracle/record_replay.lsrk').read_text()]
    for i,row in enumerate(Path('oracle/record.hex').read_text().splitlines()):
        fields=[literal(bytes.fromhex(t)) for t in row.split('\t')]
        text,sizes,lines,want=fields
        call=f'dt_record_test(text: {text}, sizes: {sizes}, lines: {lines}, want: {want})'
        tests.append(f'pub fn test_dt_record_{i}() -> u32:\n\treturn {call}')
    return '\n'.join(tests)

if __name__=='__main__':
    from stage import production
    name = sys.argv[1]
    print(production(name,Path(sys.argv[2])))
    print(globals()[name]())
