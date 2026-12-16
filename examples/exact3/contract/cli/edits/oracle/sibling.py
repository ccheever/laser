def prepare(repo,work,rust):
    folder=repo/'vendor/contract/syntax'
    entry=(folder/'cursor/entry_session.lsrk').read_text()
    grammar=(folder/'lex/grammar_table.lsrk').read_text()
    (work/'retired.lsrk').write_text(grammar[grammar.index('fn cs_matches('):].split('\n\n')[0]+'\n'+entry[entry.index('fn cs_p_exact_id'):entry.index('// Run the same boundary')])
    src=(rust/'contract/cli/src/edits.rs').read_text()
    def part(a,b):
        return src[src.index(a):src.index(b,src.index(a))]
    (work/'sibling_original.rs').write_text(
        part('fn extract_backticked_after(','/// Extract all backticked')+
        'fn query(error:&Error)->Option<(&\'static str,String)>{\n'+
        part('    let want_kind = match','    let dir = file_path')+'Some((want_kind,sym))}\n'+
        'fn select(files:&[File],want_kind:&str,sym:String,self_name:String)->Option<String>{\n    let mut matches=Vec::new();\n    for sib_file in files {let fname=sib_file.name.as_str();\n'+
        part('        if fname == self_name','        let Some(sib_text)')+
        part('        // Avoid introducing a direct','    let spec = format!')+
        'Some(matches.remove(0))}\n'+
        'fn line(matches:&[String],parsed_self:Option<File>,sym:String)->sources::UseLine{\n'+
        part('    let spec = format!', '    let parsed_self =')+part('    let use_line = match parsed_self','    use_fix_to_diagnostic_fix(file_display, text')+
        'use_line}\n')

def tests(answers,lit):
    import json
    def val(s): return lit(s.encode())
    out=['''from "sibling.lsrk" import cli_sibling_read, cli_sibling_query, cli_sibling_select, cli_sibling_line, cli_retired, cli_retired_edits
pub fn test_cli_sibling_paths() -> bool:
  if not cli_sibling_read(name: b".contract",entry: b"x"): return false
  var rows: FixedArray[u32,9]=fixed_new()
  rows[2]=1
  rows[3]=6
  rows[4]=1
  rows[5]=1
  rows[6]=1
  rows[7]=2
  if cli_sibling_select(kind: 1,sym: b"",entry: b"x",buf: b"ab",rows: rows.as_slice())!=1: return false
  if cli_sibling_select(kind: 1,sym: b"",entry: b"b",buf: b"ab",rows: rows.as_slice())!=0: return false
  if cli_sibling_read(name: b"x.test.contract",entry: b"a"): return false
  if cli_sibling_read(name: b"x.contract",entry: b"x.contract"): return false
  if cli_sibling_read(name: b"x",entry: b"a"): return false
  return cli_sibling_read(name: b"x.contract",entry: b"a")
pub fn test_cli_retired_window() -> bool:
  var starts: FixedArray[u64,10]=fixed_new()
  for i in 0..<10:
    starts[i]=as_u64(i)
  var dst: FixedArray[u32,10]=fixed_new()
  var title: FixedArray[u8,48]=fixed_new()
  let r=cli_retired_edits(id: b"a",start: 3,end: 6,starts: starts.as_slice(),edit indices: dst.as_mut_slice(),edit title: title.as_mut_slice())
  if r!=120259084296: return false
  for i in 0..<8:
    if dst[i]!=i+1: return false
  if not title.as_slice().eq_at(0,b"Rewrite retired spelling (a)"): return false
  if cli_retired_edits(id: b"a",start: 3,end: 6,starts: starts.as_slice(),edit indices: dst.as_mut_slice().take_mut(7),edit title: title.as_mut_slice())!=-1: return false
  if cli_retired_edits(id: b"a",start: 3,end: 6,starts: starts.as_slice(),edit indices: dst.as_mut_slice(),edit title: title.as_mut_slice().take_mut(27))!=-1: return false
  return cli_retired_edits(id: b"a",start: 12,end: 15,starts: starts.as_slice(),edit indices: dst.as_mut_slice(),edit title: title.as_mut_slice())==0''']
    for i,(case,) in enumerate(answers('sibling',('contract_syntax','serde_json'))):
        id,msg,tag,token,sym,name,kind,buf,rows,index,data,imports,line,want,retired,flag=json.loads(case)
        out.extend([f'pub fn test_cli_sibling_{i}() -> bool:', '  var span: FixedArray[u32,2]=fixed_new()', '  var dst: FixedArray[u8,160]=fixed_new()',
                    f'  if cli_sibling_query(id: {val(id)},msg: {val(msg)},edit span: span.as_mut_slice())!={tag}: return false'])
        if tag:
            start=msg.index(token)
            out.append(f'  if span[0]!={start} or span[1]!={start+len(token)}: return false')
        for label,values in [('rows',rows),('imports',imports)]:
            out.append(f'  var {label}: FixedArray[u32,{len(values)}]=fixed_new()')
            out.extend(f'  {label}[{j}]={v}' for j,v in enumerate(values) if v)
        call=f'cli_sibling_line(sym: {val(sym)},name: {val(name)},buf: {val(data)},rows: imports.as_slice(),edit line: span.as_mut_slice(),edit dst: dst.as_mut_slice())'
        out.extend([f'  if cli_sibling_select(kind: {kind},sym: {val(sym)},entry: b"root.contract",buf: {val(buf)},rows: rows.as_slice())!={index}: return false',
                    f'  if {call}!={len(want)}: return false',
                    f'  if span[0]!={line} or not dst.as_slice().eq_at(0,{val(want)}): return false',
                    '  if '+call.replace('dst.as_mut_slice()',f'dst.as_mut_slice().take_mut({len(want)-1})')+'!=-1: return false',
                    f'  return cli_retired(id: {val(retired)})=={str(flag).lower()}'])
    return out

def generated(count=1000000):
    from group_runner import run,rustc,evidence
    rustc('sibling','sibling_generated','--cfg','generated','-L','native=.','--extern','cli_k=libcli_k.rlib',deps=('contract_syntax','serde_json'))
    result=run(2,'sibling_generated',['./sibling_generated',str(count)])
    assert result.strip()==f'siblings={count}'
    evidence['rungs']['2'][-1]['comparisons']=dict(siblings=count)
