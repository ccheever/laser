def data(b):
    return 'b"'+''.join(f'\\x{x:02x}' for x in b)+'"'

def array(name,items,ty='u32'):
    return [f'var {name}: FixedArray[{ty},{max(1,len(items))}]=fixed_new()']+[
        f'{name}[{i}]={v}' for i,v in enumerate(items) if v]

def case(name,body):
    return f'\n@export_abi\npub fn test_apple_canvas_{name}() -> bool:\n\tfacets fuel\n\t'+'\n\t'.join(body+['return true'])+'\n'

def compare(call,result):
    if 'Err' in result:
        error=result['Err'].encode()
        return [f'if {call}!=-{len(error)}: return false',
                f'if not error.as_slice().eq_at(0,{data(error)}): return false']
    return [f'if {call}!={len(result["Ok"])}: return false']

def commands(cases):
    for i,(lists,records,result) in enumerate(cases):
        lines=['var error: FixedArray[u8,256]=fixed_new()','var offsets: FixedArray[u32,32]=fixed_new()']
        for b,record in zip(lists,records):
            lines+=compare(f'apple_canvas_records(bytes: {data(b)}, edit offsets: offsets.as_mut_slice(), edit error: error.as_mut_slice())',record)
            lines+=[f'if offsets[{j}]!={at}: return false' for j,at in enumerate(record.get('Ok',[]))]
        lines+=array('sizes',list(map(len,lists)))
        lines+=['var dst: FixedArray[AppleDrawCommand,8]=fixed_new()']
        lines+=compare(f'apple_canvas_lower(bytes: {data(sum(lists,[]))}, lengths: sizes.as_slice().take({len(lists)}), edit dst: dst.as_mut_slice(), edit error: error.as_mut_slice())',result)
        for j,fields in enumerate(result.get('Ok',[])):
            for field,v in zip(['op','a','b','c','d','e','f'],fields):
                lines.append(f'if dst[{j}].{field}!={v}: return false')
        if not result.get('Ok'):lines+=['if dst[0].op!=0: return false']
        yield case('list_'+str(i),lines)

def replay(names):
    lines=[f'if apple_canvas_supported({i})!={n}: return false' for i,n in enumerate(names+[0])]
    return case('supported',lines)
