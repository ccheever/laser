from pathlib import Path
import collections

def literal(s):
    return 'b"' + ''.join(chr(c) if 32<=c<127 and c not in (34,92)
                          else f'\\x{c:02x}' for c in s) + '"'

def expr(kind,raw,want):
    s=literal(raw)
    res=literal(want or b'')
    missing=str(want is None).lower()
    truth=str(want==b'1').lower()
    index=want.decode() if want is not None else 'CL_NONE'
    if kind=='motion': return f'cl_vocab_test_motion({s})=={truth}'
    if kind=='gesture': return f'cl_vocab_test_gesture(text: {s}, expected: {res})'
    if kind=='shadow': return f'cl_vocab_test_shadow({s})=={truth}'
    if kind=='word': return f'cl_dataset_is_word({s})=={truth}'
    if kind=='reserved': return f'cl_dataset_reserved({s})=={truth}'
    if kind=='prefix': return f'cl_dataset_word({s})=='+('CL_NONE' if want is None else str(len(raw)-len(want)))
    if kind=='part':
        a,b=map(literal,raw.split(b'\0'))
        return f'cl_dataset_part_value(property: {a}, value: {b}, shadow_ok: false, transition_ok: false)=={truth}'
    if kind=='colors':
        a,b=map(literal,raw.split(b'\0'))
        return f'cl_vocab_test_colors(prop: {a}, value: {b}, expected: {res})'
    if kind=='decl': return f'cl_part_colors_declaration({s})=={index}'
    if kind=='property':
        if want is not None: index=str([b'color',b'background-color',b'scrollbar-color'].index(want))
        return f'cl_part_colors_property({s})=={index}'
    if kind=='compile': return f'cl_vocab_compile_attr({s})=={index}'
    if kind=='role': return f'cl_vocab_takes_roles({int(raw)})=={truth}'
    if kind=='detent': return f'cl_vocab_detent_word({s})=={truth}'
    if kind=='raw':
        name=['CL_VOCAB_'+x+'_CANDIDATES' for x in ('TAG','ATTR','RENAMED','HTML')]+['CS_KEYWORDS']
        return f'cl_same(a: {name[int(raw)]}, b: {res})'
    row=slot=0
    if kind in ('default','codec','authored','accept'): row=int(raw)
    if kind in ('host','field'): row,slot=map(int,raw.split(b','))
    if kind=='roles': row=int(raw==b'true')
    tag='tags attrs renamed html_tags textmate treesitter default codec authored host roles field note edge screen accept transitions'.split().index(kind)
    return f'cl_vocab_test_write(kind: {tag}, row: {row}, slot: {slot}, input: {s}, expected: {res}, missing: {missing})'

def tests(raw):
    groups=collections.defaultdict(list)
    for line in raw.splitlines():
        tag,word,want=line.split('\t')
        groups[tag].append(expr(tag,bytes.fromhex(word),None if want=='-' else b'' if want=='=' else bytes.fromhex(want)))
    result=Path('oracle/replay.lsrk').read_text()
    for tag,checks in groups.items():
        for i in range(0,len(checks),24):
            result+=f'\npub fn test_cl_vocabulary_{tag}_{i}() -> bool:\n  facets no_gc, fuel\n'
            for check in checks[i:i+24]:
                result+=f'  if not ({check}): return false\n'
            result+='  return true\n'
    return result
