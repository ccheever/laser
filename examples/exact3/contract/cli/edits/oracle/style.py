import json
from pathlib import Path
def tokens(answers,lit):
    tests=['from "css_tokens.lsrk" import cli_css_token, cli_css_separate, cli_css_skip, cli_css_word, cli_css_compare, cli_css_custom, cli_css_decode']
    for i,(row,) in enumerate(answers('css_tokens',('cssparser','serde_json'))):
        case=json.loads(row)
        tests.append(f'pub fn test_cli_tokens_{i}() -> bool:')
        if isinstance(case,int):
            tests.extend(['  var mask: u32=0','  for j in 0..<23:',f'    if cli_css_separate(a: {i}, b: j): mask=mask|(1<<j)',f'  return mask=={case}'])
        else:
            s,k,n=case
            tests.extend(['  var stop: FixedArray[u32,1]=fixed_new()', f'  let kind=cli_css_token(s: {lit(s.encode())}, start: 0, edit stop: stop.as_mut_slice())',f'  return kind=={k}'+(f' and stop[0]=={n}' if k!=255 else '')])
    tests.append('''pub fn test_cli_css_skip() -> bool:
  var stop: FixedArray[u32,1]=fixed_new()
  if cli_css_token(s: b"", start: 0, edit stop: stop.as_mut_slice())!=255: return false
  if cli_css_skip(s: b"/*a*/x", start: 0)!=5: return false
  if cli_css_skip(s: b"/**/ a", start: 0)!=5: return false
  if cli_css_skip(s: b" /*", start: 0)!=3: return false
  if cli_css_skip(s: b"\\x09\\x0a\\x0c\\x0d x", start: 0)!=5: return false
  if cli_css_skip(s: b"/", start: 0)!=0: return false
  if cli_css_word(s: b"A", word: b"ab"): return false
  if cli_css_word(s: b"@", word: b"a"): return false
  if cli_css_word(s: b"Z", word: b"Z"): return false
  return cli_css_word(s: b"AZ", word: b"az")''')
    tests.append(Path(__file__).with_name("css_tokens.in").read_text())
    return tests

def css(answers,lit):
    tests=['from "css.lsrk" import cli_edits_resolve']
    for i,(row,) in enumerate(answers('css',('cssparser','serde_json'))):
        s,decl,budget,entries,answer=json.loads(row)
        err,text,left,changed,(first,last),reads=answer
        s=s.encode()
        table=b''
        rows=[]
        for key,value,ends in entries:
            a,b=key.encode(),value.encode()
            rows+=[len(table),len(a),len(table)+len(a),len(b),*ends]
            table+=a+b
        if i==0:
            tests+=['fn cli_edits_css_test(s: Slice[u8], decl: bool, budget: u32, edit meta: Slice[u32], edit reads: Slice[u32], edit dst: Slice[u8]) -> i64:',f'  var rows: FixedArray[u32,{len(rows)}]=fixed_new()']
            tests.extend(f'  rows[{j}]={v}' for j,v in enumerate(rows))
            tests.append(f'  return cli_edits_resolve(s:, table: {lit(table)}, rows: rows.as_slice(), declaration: decl, remaining: budget, edit meta:, edit reads:, edit dst:)')
        tests.extend([f'pub fn test_cli_css_{i}() -> bool:', '  var dst: FixedArray[u8,256]=fixed_new()', '  var meta: FixedArray[u32,6]=fixed_new()', '  var reads: FixedArray[u32,16]=fixed_new()',f'  let n=cli_edits_css_test(s: {lit(s)}, decl: {str(decl).lower()}, budget: {budget}, edit meta: meta.as_mut_slice(), edit reads: reads.as_mut_slice(), edit dst: dst.as_mut_slice())',f'  if n!={len(text.encode())} or meta[0]!={err} or meta[1]!={left}: return false'])
        if not err:
            tests.append(f'  if meta[2]!={int(changed)} or meta[3]!={first} or meta[4]!={last} or meta[5]!={len(reads)}: return false')
            for j,key in enumerate(reads):
                start=s.index(key.encode())
                tests.append(f'  if reads[{2*j}]!={start} or reads[{2*j+1}]!={start+len(key.encode())}: return false')
        tests.append(f'  return dst.as_slice().eq_at(0,{lit(text.encode())})' if text else '  return true')
    tests.append(Path(__file__).with_name("css.in").read_text())
    return tests
