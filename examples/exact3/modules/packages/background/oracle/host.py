def host_test(name,trace,lit,wire):
    lines=[name]
    for a in ('s','cmd','tmp','dst','reply'):
        lines.append(f'var {a}: FixedArray[u8, 2048]=fixed_new()')
    lines.extend(['var size: u32=0','var m: u32=0','var pair: u64=0'])
    for cmd,expected,*external in trace:
        lines.append(f'm=bg_put(edit dst: cmd.as_mut_slice(), p: 0, s: {lit(wire(cmd))})')
        for tag,completion,*request in (external[0] if external else [(None,None)]):
            head="s: s.as_slice().take(size), a: cmd.as_slice().take(m), "
            tail="edit tmp: tmp.as_mut_slice(), edit dst: dst.as_mut_slice(), edit reply: reply.as_mut_slice()"
            if tag is None:
                lines.append(f'pair=bg_native({head}{tail})')
            else:
                lines.append(f'if not bg_is(s: cmd.as_slice().take(m), at: 1, text: {lit(wire(tag))}): return false')
                if tag=='admit':
                    lines.append(f'if not gr_eq(a: cmd.as_slice().take(m), b: {lit(wire(request[0]))}): return false')
                lines.append(f'pair=bg_door({head}c: {lit(wire(completion))}, {tail})')
            lines.append('if (pair>>32)!=0:')
            lines.append('\tsize=bg_put(edit dst: s.as_mut_slice(), p: 0, s: dst.as_slice().take(as_u32(pair>>32)))')
            lines.append('m=bg_put(edit dst: cmd.as_mut_slice(), p: 0, s: reply.as_slice().take(as_u32(pair)))')
        value='' if expected is None else wire(expected)
        lines.append(f'if not gr_eq(a: cmd.as_slice().take(m), b: {lit(value)}): return false')
    return '\n\t'.join(lines+['return true\n'])
