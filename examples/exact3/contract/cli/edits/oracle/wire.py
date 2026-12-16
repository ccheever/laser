import json

def tests(answers,lit):
    tests=['from "wire.lsrk" import cli_edits_quote, cli_diagnostic_fix_to_json_value, cli_hole_info_json, cli_check_report_to_json_value']
    for i,(row,) in enumerate(answers('wire',('contract_types','serde_json'))):
        kind,title,*parts,expected=json.loads(row)
        tests += [f'pub fn test_cli_wire_{i}() -> bool:','  var dst: FixedArray[u8,1024]=fixed_new()']
        data=bytearray()
        rows=[]
        def string(value):
            b=value.encode()
            rows.extend([len(data),len(b)])
            data.extend(b)
        if kind=='quote':
            call=f'cli_edits_quote(s: {lit(title.encode())}, edit dst: dst.as_mut_slice())'
        elif kind=='report':
            tests.append('  var ends: FixedArray[u32,1]=fixed_new()')
            call=f'cli_check_report_to_json_value(file: {lit(title.encode())}, ok: {str(parts[0]).lower()}, errors: 0, diagnostics: b"", ends: ends.as_slice().take(0), edit dst: dst.as_mut_slice())'
        else:
            string(title)
            if kind=='fix':
                fn='cli_diagnostic_fix_to_json_value'
                tag,files=parts
                rows.append(tag)
                for name,rev,reps in files:
                    string(name)
                    string(rev)
                    rows.append(len(reps))
                    for a,b,x in reps:
                        rows.extend([a,b])
                        string(x)
            else:
                fn='cli_hole_info_json'
                typename,scope,candidates=parts
                string(typename)
                rows.append(len(scope))
                for name,t in scope:
                    string(name)
                    string(t)
                for x in candidates: string(x)
            tests.append(f'  var rows: FixedArray[u64,{len(rows)}]=fixed_new()')
            tests.extend(f'  rows[{j}]={v}' for j,v in enumerate(rows) if v)
            call=f'{fn}(buf: {lit(data)}, rows: rows.as_slice(), edit dst: dst.as_mut_slice())'
        n=len(expected.encode())
        tests.append('  if '+call.replace('dst.as_mut_slice()',f'dst.as_mut_slice().take_mut({n-1})')+'!=-1: return false')
        tests.append('  if '+call.replace('dst.as_mut_slice()',f'dst.as_mut_slice().take_mut({n})')+f'!={n}: return false')
        tests.append(f'  return dst.as_slice().eq_at(0,{lit(expected.encode())})')
    for i,(kind,rows,data) in enumerate([
        ('fix',[0,0],b''),('fix',[0,0,3],b''),('fix',[0,0,0,1],b''),('fix',[0,0,0,0,0,0,0,1],b''),
        ('fix',[1,0,0],b''),('fix',[0,1,0],b''),('fix',[0,1,0],b'\xff'),('hole',[0,0,0],b''),
        ('hole',[0]*6,b''),('hole',[0,0,0,0,1],b''),('hole',[0,0,0,0,0,0,1],b'')]):
        fn='cli_hole_info_json' if kind=='hole' else 'cli_diagnostic_fix_to_json_value'
        tests.extend([f'pub fn test_cli_wire_bad_{i}() -> bool:',f'  var rows: FixedArray[u64,{len(rows)}]=fixed_new()', '  var dst: FixedArray[u8,240]=fixed_new()'])
        tests.extend(f'  rows[{j}]={v}' for j,v in enumerate(rows) if v)
        tests.append(f'  return {fn}(buf: {lit(data)}, rows: rows.as_slice(), edit dst: dst.as_mut_slice())==-2')
    tests.append(r'''pub fn test_cli_wire_provider() -> bool:
  var ends: FixedArray[u32,2]=fixed_new()
  var dst: FixedArray[u8,112]=fixed_new()
  if cli_check_report_to_json_value(file: b"x", ok: false, errors: 1, diagnostics: b"{}", ends: ends.as_slice(), edit dst: dst.as_mut_slice())!=-2: return false
  ends[0]=2
  ends[1]=4
  if cli_check_report_to_json_value(file: b"x", ok: false, errors: 1, diagnostics: b"{}", ends: ends.as_slice(), edit dst: dst.as_mut_slice())!=-2: return false
  if cli_check_report_to_json_value(file: b"x", ok: false, errors: 1, diagnostics: b"{}{}", ends: ends.as_slice().take(1), edit dst: dst.as_mut_slice())!=-2: return false
  if cli_check_report_to_json_value(file: b"x", ok: false, errors: 1, diagnostics: b"\xff", ends: ends.as_slice(), edit dst: dst.as_mut_slice())!=-2: return false
  if cli_check_report_to_json_value(file: b"x", ok: false, errors: 1, diagnostics: b"{}{}", ends: ends.as_slice(), edit dst: dst.as_mut_slice())<0: return false
  return dst.as_slice().eq_at(0,b"{\"diagnostics\":[{},{}],\"errors\":1,\"file\":\"x\",\"ok\":false}")''')
    tests.append('''pub fn test_cli_wire_partial() -> bool:
  var rows: FixedArray[u64,12]=fixed_new()
  var dst: FixedArray[u8,80]=fixed_new()
  rows[3]=1
  rows[7]=1
  if cli_diagnostic_fix_to_json_value(buf: b"", rows: rows.as_slice(), edit dst: dst.as_mut_slice().take_mut(28))!=-2: return false
  return cli_diagnostic_fix_to_json_value(buf: b"", rows: rows.as_slice().take(3), edit dst: dst.as_mut_slice().take_mut(59))==-1''')
    return tests
