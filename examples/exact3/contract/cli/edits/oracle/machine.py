import json

def tests(answers,lit):
    tests=['from "machine.lsrk" import cli_apply_machine_fixes, cli_machine_file, cli_check_and_fix_path']
    for i,(row,) in enumerate(answers('machine',('serde_json',))):
        paths,items,result,after,detail=json.loads(row)
        rows=[]
        names=b''
        for tag,key,_,_ in items:
            name=paths[key].encode()
            rows.extend([tag,len(names),len(name)])
            names+=name
        tests.append(f'pub fn test_cli_machine_{i}() -> bool:')
        for k in ['rows','order','ends']:
            tests.append(f'  var {k}: FixedArray[u32,{max(1,len(rows))}]=fixed_new()')
        tests+=['  var dst: FixedArray[u8,200]=fixed_new()']
        tests.extend(f'  rows[{j}]={x}' for j,x in enumerate(rows) if x)
        count=sum(tag==0 for tag,*_ in items)
        tests.append(f'  if cli_apply_machine_fixes(names: {lit(names)}, rows: rows.as_slice().take({len(rows)}), edit order: order.as_mut_slice(), edit ends: ends.as_mut_slice())!={count}: return false')
        at=0
        for key,path in enumerate(paths):
            group=[j for j,item in enumerate(items) if item[:2]==[0,key]]
            if not group: continue
            tests.append(f'  if ends[{at}]!={at+len(group)}: return false')
            for j in group:
                tests.append(f'  if order[{at}]!={j}: return false')
                at+=1
            ok=after[key] is not None
            call=f'cli_machine_file(stage: 0, ok: {str(ok).lower()}, file: {lit(path.encode())}, revision: {lit(items[group[0]][2].encode())}, data: {lit(("abc" if ok else detail).encode())}, edit dst: dst.as_mut_slice())'
            if ok and after[key]!='abc':
                assert after[key]==''.join(items[j][3] for j in group)+'abc'
                tests.append(f'  if {call}!=-4: return false')
            else:
                reason=result['Err'].encode()
                assert path in result['Err'] and after[key+1:]==['abc']*(len(paths)-key-1)
                tests+=[f'  if {call}!={len(reason)}: return false',f'  if not dst.as_slice().eq_at(0,{lit(reason)}): return false']
                break
        if 'Ok' in result: assert count==result['Ok']
        tests.append('  return true')
    tests.append(r'''pub fn test_cli_machine_states() -> bool:
  var state: FixedArray[u64,2]=fixed_new()
  if cli_check_and_fix_path(stage: 0, ok: true, edits: 0, edit state: state.as_mut_slice())!=0: return false
  if cli_check_and_fix_path(stage: 1, ok: false, edits: 0, edit state: state.as_mut_slice())!=0: return false
  for i in 0..<2:
    if cli_check_and_fix_path(stage: 0, ok: false, edits: 0, edit state: state.as_mut_slice())!=1: return false
    if cli_check_and_fix_path(stage: 1, ok: false, edits: 7, edit state: state.as_mut_slice())!=2: return false
  if state[0]!=2 or state[1]!=14: return false
  if cli_check_and_fix_path(stage: 1, ok: true, edits: 1, edit state: state.as_mut_slice())!=-2: return false
  if cli_check_and_fix_path(stage: 0, ok: false, edits: 0, edit state: state.as_mut_slice())!=0: return false
  state[0]=3
  if cli_check_and_fix_path(stage: 0, ok: true, edits: 0, edit state: state.as_mut_slice())!=-2: return false
  state[0]=0
  if cli_check_and_fix_path(stage: 2, ok: false, edits: 1, edit state: state.as_mut_slice())!=-2: return false
  if cli_check_and_fix_path(stage: 1, ok: false, edits: 18446744073709551601, edit state: state.as_mut_slice())!=2: return false
  if cli_check_and_fix_path(stage: 1, ok: false, edits: 1, edit state: state.as_mut_slice())!=-3: return false
  return cli_check_and_fix_path(stage: 0, ok: true, edits: 0, edit state: state.as_mut_slice().take_mut(1))==-1
pub fn test_cli_machine_write() -> bool:
  var dst: FixedArray[u8,24]=fixed_new()
  if cli_machine_file(stage: 1, ok: true, file: b"x", revision: b"", data: b"", edit dst: dst.as_mut_slice())!=-5: return false
  if cli_machine_file(stage: 1, ok: false, file: b"x", revision: b"", data: b"oops", edit dst: dst.as_mut_slice())!=22: return false
  if not dst.as_slice().eq_at(0,b"cannot write \x60x\x60: oops"): return false
  if cli_machine_file(stage: 0, ok: true, file: b"x", revision: b"", data: b"", edit dst: dst.as_mut_slice())!=-1: return false
  if cli_machine_file(stage: 2, ok: false, file: b"x", revision: b"", data: b"", edit dst: dst.as_mut_slice())!=-2: return false
  if cli_machine_file(stage: 0, ok: true, file: b"\xff", revision: b"", data: b"", edit dst: dst.as_mut_slice())!=-2: return false
  return cli_machine_file(stage: 1, ok: true, file: b"x", revision: b"", data: b"\xff", edit dst: dst.as_mut_slice())==-2''')
    for i,(words,limit,limit2,err) in enumerate([([3,0,0],1,1,-2),([0,0],1,1,-2),([0,0,1],1,1,-2),([0,1,1],1,1,-2),([0,2,0],1,1,-2),([0,1,0],0,1,-1),([0,0,0],1,0,-1)]):
        tests.extend([f'pub fn test_cli_machine_bad_{i}() -> bool:',f'  var rows: FixedArray[u32,{len(words)}]=fixed_new()','  var order: FixedArray[u32,1]=fixed_new()','  var ends: FixedArray[u32,1]=fixed_new()'])
        tests.extend(f'  rows[{j}]={x}' for j,x in enumerate(words) if x)
        tests.append(f'  return cli_apply_machine_fixes(names: b"\\xff", rows: rows.as_slice(), edit order: order.as_mut_slice().take_mut({limit}), edit ends: ends.as_mut_slice().take_mut({limit2}))=={err}')
    return tests
