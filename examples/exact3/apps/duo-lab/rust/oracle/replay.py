cases=[]
for i,row in enumerate(vectors.splitlines()):
    name,*values=row.split(' ')
    case=f'pub fn test_case_{i}() -> bool:\n'
    if name=='repeat':
        case+='\tvar buf: FixedArray[u8, 65536]=fixed_new()\n'
        for x in 'ab':
            case+=f'\tlet {x}=duo_query(s: b"feed", argc: 0, size: 200, factor: 1664525, edit dst: buf.as_mut_slice())\n'
        case+=f'\treturn ((as_u64(a)>>32)+(as_u64(b)>>32))=={values[0]}\n'
    elif len(values)==1:
        case+='\tvar buf: FixedArray[u8, 1]=fixed_new()\n'
        case+=f'\treturn duo_query(s: {literal(name.encode())}, argc: {int(values[0]=="-3")}, size: 0, factor: 0, edit dst: buf.as_mut_slice())=={values[0]}\n'
    else:
        size,factor,draws,raw=values
        b=bytes.fromhex(raw)
        case+=f'\tvar buf: FixedArray[u8, {len(b)}]=fixed_new()\n'
        case+=f'\tlet code=duo_query(s: b"{name}", argc: 0, size: {size}, factor: {factor}, edit dst: buf.as_mut_slice())\n'
        case+=f'\treturn code=={(int(draws)<<32)+len(b)} and base_compare(a: buf.as_slice(), b: {literal(b)})==0\n'
        if size=='4294967295':
            case=case.replace('duo_query(', 'duo_answer(').replace(f'size: {size}, factor: {factor}, ', '')
    cases.append(case)
replay(''.join(cases)+Path('oracle/test.lsrk').read_text())
