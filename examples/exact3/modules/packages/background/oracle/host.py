def host_test(name,trace,lit,wire):
    lines=[name]
    for a in ('s','tmp','dst','reply'):
        lines.append(f'var {a}: FixedArray[u8, 4096]=fixed_new()')
    lines.append('var size: u32=0')
    for i,(cmd,expected) in enumerate(trace):
        lines.append(f'let pair{i}=bg_native(s: s.as_slice().take(size), a: {lit(wire(cmd))}, edit tmp: tmp.as_mut_slice(), edit dst: dst.as_mut_slice(), edit reply: reply.as_mut_slice())')
        value='' if expected is None else wire(expected)
        lines.append(f'if as_u32(pair{i})!={len(value.encode())}: return false')
        if value:
            lines.append(f'if not gr_eq(a: reply.as_slice().take(as_u32(pair{i})), b: {lit(value)}): return false')
        lines.append(f'if (pair{i}>>32)!=0:')
        lines.append(f'\tsize=bg_put(edit dst: s.as_mut_slice(), p: 0, s: dst.as_slice().take(as_u32(pair{i}>>32)))')
    return '\n\t'.join(lines+['return true\n'])
