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

def shapes(rows):
    for i,row in enumerate(rows):
        n=len(row['bytes'])+1
        lines=[f'var runs: FixedArray[AppleSpan,{len(row["runs"])}]=fixed_new()',
               f'var bounds: FixedArray[u32,{n}]=fixed_new()',
               'var jobs: FixedArray[AppleCanvasShape,65]=fixed_new()',
               'var parts: FixedArray[AppleCanvasPart,65]=fixed_new()']
        for k,(start,size) in enumerate(row['runs']):
            lines.append(f'runs[{k}]=AppleSpan(start: {start}, len: {size})')
        lines.append(f'let n=apple_canvas_width(bytes: {data(row["bytes"])}, runs: runs.as_slice(), mode: {row["mode"]}, anywhere: {str(row["anywhere"]).lower()}, edit bounds: bounds.as_mut_slice(), edit jobs: jobs.as_mut_slice(), edit parts: parts.as_mut_slice())')
        if row['mode'] in (1,2):
            assert row['width']==0x7f800000 and not row['events']
            lines.append(f'if n!=-3 or apple_canvas_offer()!={row["width"]}: return false')
        else:
            expect=[]
            for hyphen,fields,answer in row['events']:
                expect += [int(hyphen),len(fields)]
                expect.extend(v for f in fields for v in f)
            lines+=array('expected',expect)+array('answers',[e[2] for e in row['events']])
            lines+=['if n<0 or n>65: return false',
                    f'if not apple_canvas_check_parts(jobs: jobs.as_slice(), limit: as_u32(n), parts: parts.as_slice(), expected: expected.as_slice().take({len(expect)}), repeats: {row["repeats"]}, calls: {row["calls"]}): return false',
                    f'if apple_canvas_finish(jobs: jobs.as_slice(), limit: as_u32(n), answers: answers.as_slice().take({len(row["events"])}))!={row["width"]}: return false']
        yield case('shape_'+str(i),lines)

def rosters(rows):
    for i,(raw,names) in enumerate(rows):
        n=-1 if names is None else len(names)
        lines=['var names: FixedArray[AppleSpan,8]=fixed_new()','var text: FixedArray[u8,128]=fixed_new()',
               f'if apple_canvas_roster(s: {data(raw.encode())}, edit names: names.as_mut_slice(), edit text: text.as_mut_slice())!={n}: return false']
        start=0
        for j,name in enumerate(names or []):
            b=name.encode()
            lines.append(f'if names[{j}].start!={start} or names[{j}].len!={len(b)} or not text.as_slice().eq_at({start},{data(b)}): return false')
            start+=len(b)
        yield case('roster_'+str(i),lines)
