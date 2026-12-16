import json

def tests(answers,lit):
    tests=['from "slate.lsrk" import cli_slate_legacy_fix, cli_record_copy_replacement, cli_edits_append, cli_edits_id']
    for i,(row,) in enumerate(answers('slate',('contract_syntax','serde_json'))):
        id,src,l,a,b,ans=json.loads(row)
        tests+=[f'pub fn test_cli_slate_{i}() -> bool:', '  var stack: FixedArray[u32,64]=fixed_new()', '  var meta: FixedArray[u32,3]=fixed_new()', '  var dst: FixedArray[u8,512]=fixed_new()', '  var tmp: FixedArray[u8,256]=fixed_new()']
        args=f'src: {lit(src.encode())}, line: {l}, col: {a}, end_col: {b}, edit stack: stack.as_mut_slice(), edit meta: meta.as_mut_slice(), edit dst: dst.as_mut_slice()'
        call=f'cli_slate_legacy_fix(id: {lit(id.encode())}, {args}, edit tmp: tmp.as_mut_slice())'
        if ans:
            lo,hi,rep,title=ans
            expected=(rep+title).encode()
            tests+=[f'  if {call}!={len(expected)}: return false',f'  if meta[0]!={lo} or meta[1]!={hi} or meta[2]!={len(rep.encode())}: return false', f'  return dst.as_slice().eq_at(0,{lit(expected)})']
        else:
            tests.append(f'  return {call}==0')
    tests.append('''pub fn test_cli_slate_small() -> bool:
  var stack: FixedArray[u32,1]=fixed_new()
  var meta: FixedArray[u32,3]=fixed_new()
  var short: FixedArray[u32,1]=fixed_new()
  var dst: FixedArray[u8,3]=fixed_new()
  var tmp: FixedArray[u8,32]=fixed_new()
  if cli_edits_append(pos: 1, s: b"aa", edit dst: dst.as_mut_slice())!=3: return false
  if cli_edits_append(pos: 1, s: b"aaa", edit dst: dst.as_mut_slice())!=4294967295: return false
  if cli_edits_append(pos: 3, s: b"", edit dst: dst.as_mut_slice())!=3: return false
  if cli_edits_append(pos: 4, s: b"", edit dst: dst.as_mut_slice())!=4294967295: return false
  if cli_record_copy_replacement(src: b"R(abcd)", line: 1, col: 1, end_col: 2, edit stack: stack.as_mut_slice(), edit meta: meta.as_mut_slice(), edit dst: dst.as_mut_slice())!=-1: return false
  if cli_record_copy_replacement(src: b"R(\\nxy)", line: 1, col: 1, end_col: 2, edit stack: stack.as_mut_slice(), edit meta: meta.as_mut_slice(), edit dst: dst.as_mut_slice())!=-1: return false
  if cli_record_copy_replacement(src: b"R(\\nx)", line: 1, col: 1, end_col: 2, edit stack: stack.as_mut_slice(), edit meta: meta.as_mut_slice(), edit dst: dst.as_mut_slice())!=3: return false
  if cli_record_copy_replacement(src: b"R(x)", line: 1, col: 1, end_col: 2, edit stack: stack.as_mut_slice(), edit meta: short.as_mut_slice(), edit dst: dst.as_mut_slice())!=-1: return false
  if cli_slate_legacy_fix(id: b"type-legacy-record-copy", src: b"R(x)", line: 1, col: 1, end_col: 2, edit stack: stack.as_mut_slice(), edit meta: meta.as_mut_slice(), edit dst: dst.as_mut_slice(), edit tmp: tmp.as_mut_slice())!=-1: return false
  if cli_slate_legacy_fix(id: b"\\xff", src: b"", line: 1, col: 1, end_col: 2, edit stack: stack.as_mut_slice(), edit meta: meta.as_mut_slice(), edit dst: dst.as_mut_slice(), edit tmp: tmp.as_mut_slice())!=-2: return false
  if cli_slate_legacy_fix(id: b"x", src: b"\\xff", line: 1, col: 1, end_col: 2, edit stack: stack.as_mut_slice(), edit meta: meta.as_mut_slice(), edit dst: dst.as_mut_slice(), edit tmp: tmp.as_mut_slice())!=-2: return false
  return cli_edits_id(95) and not cli_edits_id(96)''')
    return tests
