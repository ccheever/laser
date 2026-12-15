import json, re

def literal(xs):
    return 'b"'+''.join('\\x%02x'%x for x in xs)+'"'

def generate(traces,case):
    schema,=[r for r in traces if r.startswith("schema ")]
    root=schema.split()[1]
    types,fields,names=map(json.loads,re.findall(r'\[.*?\]',schema))
    init=["var entries: Arena[CdPoll]=arena_new(0)","var dst: FixedArray[u8, 512]=fixed_new()"]
    for key,xs in [("types",types),("fields",fields)]:
        init.append(f"var {key}: FixedArray[u32, {len(xs)}]=fixed_new()")
        init.extend(f"{key}[{i}]={x}" for i,x in enumerate(xs) if x)
    args=f'types: types.as_slice(), fields: fields.as_slice(), names: {literal(names)}, edit dst: dst.as_mut_slice()'
    assert sum(r.startswith(('nopoll ','poll ')) and (r.startswith('nopoll ') or r.split()[2]=='0') for r in traces)==8
    for row in traces:
        if not row.startswith(('nopoll ','poll ')): continue
        op,i,*x=row.split()
        text,*answers=map(json.loads,re.findall(r'\[.*?\]',row))
        call=f'cd_from_module(text: {literal(text)}, resource: 4, ty: {root}, edit entries:)'
        if op=='nopoll':
            case('no_poll_'+i,init[0]+'\n\treturn not '+call)
            continue
        j,at,index=x[:3]
        if j=='0':
            steps=init.copy()
            call=call[:-1].replace("cd_from_module","cd_open_poll")+", "+args+")"
        else:
            call=f"cd_step_poll(edit entries:, index: 0, now: f64_to_bits(23.0), nominal: f64_to_bits(5.0), cutoff: f64_to_bits(31.0), live: {str(j=='1').lower()}, {args})"
        value,=answers
        if j!='0':
            steps.append(f'var dst{j}: FixedArray[u8, 512]=fixed_new()')
        buf='dst' if j=='0' else 'dst'+j
        call=call.replace('dst.as_mut_slice',buf+'.as_mut_slice')
        steps.extend([f'if {call}!={len(value)}: return false',f'if not {buf}.as_slice().eq_at(0, {literal(value)}): return false',
            f'let d{j}=cd_book_due(mutation: CdDue(at: 0, tag: 0, id: 0), entries:)',
            f'if d{j}.tag!=4 or d{j}.id!={index} or d{j}.at!={at}: return false'])
        if j=='0': steps.append("if cd_poll_index(entries:, resource: 4)!=0: return false")
        if j=='2': case('poll_'+i,'\n\t'.join(steps+['return true']))

def printed(traces,case):
    row,=[r for r in traces if r.startswith('print ')]
    types,fields,names,roots,value=map(json.loads,re.findall(r'\[.*?\]',row))
    steps=['var dst: FixedArray[u8, 512]=fixed_new()']
    for key,xs in [("types",types),("fields",fields),("roots",roots)]:
        steps.append(f"var {key}: FixedArray[u32, {len(xs)}]=fixed_new()")
        steps.extend(f"{key}[{i}]={x}" for i,x in enumerate(xs) if x)
    steps.append(f"if cd_type_print(types: types.as_slice(), fields: fields.as_slice(), roots: roots.as_slice(), names: {literal(names)}, edit dst: dst.as_mut_slice())!={len(value)}: return false")
    steps.append(f"return dst.as_slice().eq_at(0, {literal(value)})")
    case("printed","\n\t".join(steps))
