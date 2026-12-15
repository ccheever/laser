from join import src
oracle=src/"oracle"

def literal(h):
    return 'b"'+''.join(chr(x) if 32<=x<127 and x not in (34,92) else f'\\x{x:02x}' for x in bytes.fromhex(h))+'"'

def replay(raw):
    tests = []
    for line in raw.splitlines():
        kind, data, *fields, want = line.split('\t')
        if kind=='packet':
            op,rows,args,result=fields
            tests.append(f'  if not cl_sources_packet(op: {op}, data: {literal(data)}, raw: {literal(rows)}, args: {literal(args)}, expected: {literal(result)}, message: {literal(want)}): return false\n')
            continue
        if kind in ('grant','expressions','secrets','send'):
            f=fields
            if kind=='grant':
                call=f'grant(url: {literal(data)}, serving: {f[0]}, tag: {f[1]}, want: {literal(want)})'
            elif kind=='expressions':
                call=f'expr(s: {literal(data)}, tag: {f[0]}, want: {literal(want)})'
            elif kind=='secrets':
                call=f'secrets(data: {literal(data)}, raw: {literal(f[0])}, want: {literal(want)})'
            else:
                call=f'send(data: {literal(data)}, raw: {literal(f[0])}, name: {literal(f[1])}, commands: {f[2]}, want: {want})'
            tests.append(f'  if not cl_sources_replay_{call}: return false\n')
            continue
        if kind=='roots':
            tests.append(f'  if not cl_sources_replay_roots(data: {literal(data)}, raw: {literal(fields[0])}, states: {fields[1]}, want: {literal(want)}): return false\n')
            continue
        assert kind=='pointer'
        tests.append(f'  if cl_sources_pointer_ok({literal(data)})!={want}: return false\n')
    return (oracle/'replay.lsrk').read_text()+''.join(f'\npub fn test_cl_sources_{i}() -> bool:\n  facets no_gc, fuel\n'+
                   ''.join(tests[i:i+10])+'  return true\n' for i in range(0,len(tests),10))
