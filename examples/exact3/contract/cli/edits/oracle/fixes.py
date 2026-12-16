import json

def tests(answers,lit,module):
    tests=[f'from "{module}.lsrk" import cli_edits_{module}']
    for i,(row,) in enumerate(answers(module,('contract_syntax','serde_json'))):
        id,src,l,a,b,*extra,ans=json.loads(row)
        args=f'id: {lit(id.encode())}, src: {lit(src.encode())}, line: {l}, col: {a}, end_col: {b}, '
        if extra: args+=f'msg: {lit(extra[0].encode())}, '
        args+='edit meta: meta.as_mut_slice(), edit dst: dst.as_mut_slice(), edit tmp: tmp.as_mut_slice()'
        call=f'cli_edits_{module}({args})'
        tests+=[f'pub fn test_cli_{module}_{i}() -> bool:', '  var meta: FixedArray[u32,3]=fixed_new()', '  var dst: FixedArray[u8,512]=fixed_new()', '  var tmp: FixedArray[u8,256]=fixed_new()']
        if i==0:
            for label,size,err in [('meta',2,-1),('dst',1,-1),('tmp',1,-1)]:
                key=label+'.as_mut_slice()'
                tests.append('  if '+call.replace(key,key+f'.take_mut({size})')+f'!={err}: return false')
            tests.append('  if '+call.replace(lit(id.encode()),r'b"\xff"')+'!=-2: return false')
        if ans:
            lo,hi,rep,title=ans
            expected=(rep+title).encode()
            tests+=[f'  if {call}!={len(expected)}: return false',f'  if meta[0]!={lo} or meta[1]!={hi} or meta[2]!={len(rep.encode())}: return false', f'  return dst.as_slice().eq_at(0,{lit(expected)})']
        else:
            tests.append(f'  return {call}==0')
    return tests
