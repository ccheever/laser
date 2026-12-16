import json

def prepare(rust,work):
    src=(rust/'contract/cli/src/migrate_styles.rs').read_text()
    (work/'original_location.rs').write_text(src[src.index('fn original_location('):src.index('fn manual(')])

def tests(answers,lit):
    tests=['from "location.lsrk" import cli_edits_location']
    for i,(row,) in enumerate(answers('location',('contract_syntax','serde_json'))):
        before,after,l,c,line,col,end,msg,*width=json.loads(row)
        last=width[0] if width else c+3
        tests+=[f'pub fn test_cli_location_{i}() -> bool:','  var meta: FixedArray[u32,3]=fixed_new()', '  var dst: FixedArray[u8,100]=fixed_new()']
        tests.extend(f'  var {k}: FixedArray[u32,100]=fixed_new()' for k in ('old','new','stack'))
        call=f'cli_edits_location(before: {lit(before.encode())}, after: {lit(after.encode())}, msg: b"why?", line: {l}, col: {c}, end_col: {last}, edit old: old.as_mut_slice(), edit new: new.as_mut_slice(), edit stack: stack.as_mut_slice(), edit meta: meta.as_mut_slice(), edit dst: dst.as_mut_slice())'
        if i==3:
            tests.append('  if '+call.replace('dst.as_mut_slice()', 'dst.as_mut_slice().take_mut(1)')+'!=-1: return false')
        if width:
            tests.append('  if '+call.replace('dst.as_mut_slice()', 'dst.as_mut_slice().take_mut(4)')+'!=4: return false')
        if i==5:
            for k in ('old','new','meta','dst'):
                key=k+'.as_mut_slice()'
                tests.append('  if '+call.replace(key,key+'.take_mut(0)')+'!=-1: return false')
            for s in ['why?',before,after]:
                tests.append('  if '+call.replace(lit(s.encode()),r'b"\xff"')+'!=-2: return false')
            tests.append('  if '+call.replace(f'end_col: {last}','end_col: 0')+'!=-2: return false')
        tests.append(f'  if {call}!={len(msg.encode())}: return false')
        tests.append(f'  return meta[0]=={line} and meta[1]=={col} and meta[2]=={end} and dst.as_slice().eq_at(0,{lit(msg.encode())})')
    return tests
