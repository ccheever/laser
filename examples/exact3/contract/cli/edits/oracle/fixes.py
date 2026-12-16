import json

def tests(answers,lit,module):
    tests=[f'from "{module}.lsrk" import cli_edits_{module}']
    for i,(row,) in enumerate(answers(module,('contract_syntax','serde_json'))):
        id,src,l,a,b,*extra,ans=json.loads(row)
        args=f'id: {lit(id.encode())}, src: {lit(src.encode())}, line: {l}, col: {a}, end_col: {b}, '
        if extra: args+=f'msg: {lit(extra[0].encode())}, '
        if module=='suggest': args+='candidates: 4294967295, candidate: b"", edit stack: stack.as_mut_slice(), '
        args+='edit meta: meta.as_mut_slice(), edit dst: dst.as_mut_slice(), edit tmp: tmp.as_mut_slice()'
        call=f'cli_edits_{module}({args})'
        tests+=[f'pub fn test_cli_{module}_{i}() -> bool:', '  var meta: FixedArray[u32,3]=fixed_new()', '  var dst: FixedArray[u8,512]=fixed_new()', '  var tmp: FixedArray[u8,256]=fixed_new()']
        if module=='suggest': tests.append('  var stack: FixedArray[u32,64]=fixed_new()')
        if module=='suggest' and id=='type-match-nonexhaustive' and ans and src=='match x:':
            for size in [0,1,2,3,4,5,6]:
                tests.append('  if '+call.replace('tmp.as_mut_slice()',f'tmp.as_mut_slice().take_mut({size})')+'!=-1: return false')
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
    if module=='suggest':
        tests.extend(['pub fn test_cli_hole_candidates() -> bool:', '  var stack: FixedArray[u32,4]=fixed_new()', '  var meta: FixedArray[u32,3]=fixed_new()', '  var dst: FixedArray[u8,64]=fixed_new()', '  var tmp: FixedArray[u8,32]=fixed_new()'])
        tests.append(r'  if cli_edits_suggest(id: b"type-hole", src: b"?", line: 1, col: 1, end_col: 2, msg: b"", candidates: 1, candidate: b"\xff", edit stack: stack.as_mut_slice(), edit meta: meta.as_mut_slice(), edit dst: dst.as_mut_slice(), edit tmp: tmp.as_mut_slice())!=-2: return false')
        for n,val,want in [(0,'a',0),(2,'a',0),(1,'a',len("aFill typed hole `?` with `a`"))]:
            tests.append(f'  if cli_edits_suggest(id: b"type-hole", src: b"?", line: 1, col: 1, end_col: 2, msg: b"", candidates: {n}, candidate: b"{val}", edit stack: stack.as_mut_slice(), edit meta: meta.as_mut_slice(), edit dst: dst.as_mut_slice(), edit tmp: tmp.as_mut_slice())!={want}: return false')
        tests.append('  return meta[0]==0 and meta[1]==1 and meta[2]==1 and dst[0]==97')
    return tests
