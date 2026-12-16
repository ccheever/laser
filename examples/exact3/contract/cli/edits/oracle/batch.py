import json

def tests(answers,lit):
    checks=['from "replacements.lsrk" import cli_sha256_revision, cli_check_report_error_count, cli_fix_applicability_as_str, cli_apply_replacements']
    for i,(row,) in enumerate(answers('replacements',('serde_json',))):
        kind,*data=json.loads(row)
        checks+=[f'pub fn test_cli_replacements_{i}() -> bool:']
        if kind=='batch':
            src,edits,n,result,flags,errors=data
            checks+=['  var count: FixedArray[u32,1]=fixed_new()','  var rows: FixedArray[u32,40]=fixed_new()','  var order: FixedArray[u32,10]=fixed_new()']
            rows=[]
            buf=b''
            for a,b,text in edits:
                encoded=text.encode()
                rows.extend([a,b,len(buf),len(encoded)])
                buf+=encoded
            checks.extend(f'  rows[{k}]={v}' for k,v in enumerate(rows) if v)
            checks.append(f'  if cli_check_report_error_count({lit(bytes(flags))})!={errors}: return false')
            call=f'cli_apply_replacements(src: {lit(src.encode())}, bytes: {lit(buf)}, rows: rows.as_slice().take({len(rows)}), edit order: order.as_mut_slice(), edit count: count.as_mut_slice(), edit dst: dst.as_mut_slice())'
        elif kind=='hash':
            src,result=data
            call=f'cli_sha256_revision(src: {lit(src.encode())}, edit dst: dst.as_mut_slice())'
        else:
            result=data[0]
            call=f'cli_fix_applicability_as_str(tag: {i}, edit dst: dst.as_mut_slice())'
        size=len(result.encode())
        checks.extend([f'  var dst: FixedArray[u8,{max(1,size)}]=fixed_new()', f'  if {call}!={size}: return false'])
        if kind=='batch': checks.append(f'  if count[0]!={n}: return false')
        checks.append(f'  return dst.as_slice().eq_at(0,{lit(result.encode())})' if size else '  return true')
    checks.append('''pub fn test_cli_replacements_refusals() -> bool:
  var dst: FixedArray[u8,70]=fixed_new()
  if cli_sha256_revision(src: b"", edit dst: dst.as_mut_slice())!=-1: return false
  if cli_sha256_revision(src: b"\\xff", edit dst: dst.as_mut_slice())!=-2: return false
  if cli_fix_applicability_as_str(tag: 3, edit dst: dst.as_mut_slice())!=-2: return false
  var small: FixedArray[u8,1]=fixed_new()
  if cli_fix_applicability_as_str(tag: 0, edit dst: small.as_mut_slice())!=-1: return false
  if cli_check_report_error_count(b"\\x02")!=-2: return false
  return cli_check_report_error_count(b"")==0''')
    for i,(a,b,off,k,src,buf,words,cap,expected) in enumerate([
        (0,0,0,0,b'',b'',3,1,-2),(0,0,0,0,b'\xff',b'',4,1,-2),(0,0,0,0,b'',b'',4,0,-1),
        (0,0,1,0,b'',b'',4,1,-2),(0,0,0,1,b'',b'',4,1,-2),(0,0,0,1,b'',b'\xff',4,1,-2),
        (0,0,0,2,b'',b'aa',4,1,-1),(2,2,0,0,b'aa',b'',4,1,-1),(0,0,0,0,b'aa',b'',4,1,-1)]):
        checks.append(f'''pub fn test_cli_batch_refuse_{i}() -> bool:
  var dst: FixedArray[u8,1]=fixed_new()
  var order: FixedArray[u32,1]=fixed_new()
  var count: FixedArray[u32,1]=fixed_new()
  var rows: FixedArray[u32,4]=fixed_new()
  rows[0]={a}
  rows[1]={b}
  rows[2]={off}
  rows[3]={k}
  count[0]=7
  let res=cli_apply_replacements(src: {lit(src)}, bytes: {lit(buf)}, rows: rows.as_slice().take({words}), edit order: order.as_mut_slice().take_mut({cap}), edit count: count.as_mut_slice(), edit dst: dst.as_mut_slice())
  return res=={expected} and count[0]==7''')
    checks.append('''pub fn test_cli_batch_exact_prefix() -> bool:
  var dst: FixedArray[u8,1]=fixed_new()
  var order: FixedArray[u32,1]=fixed_new()
  var count: FixedArray[u32,1]=fixed_new()
  var rows: FixedArray[u32,4]=fixed_new()
  rows[0]=1
  rows[1]=2
  let n=cli_apply_replacements(src: b"ab", bytes: b"", rows: rows.as_slice(), edit order: order.as_mut_slice(), edit count: count.as_mut_slice(), edit dst: dst.as_mut_slice())
  return n==1 and dst[0]==97 and count[0]==1''')
    return checks
