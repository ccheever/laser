def prepare(repo,work,rust):
    from shutil import copyfile
    copyfile(repo.parent/'shared/diagnostics.lsrk',work/'diagnostics.lsrk')
    foundation=repo/'vendor/contract/lower/foundation'
    header=(foundation/'bytes.lsrk').read_text().split('// A failed append')[0]
    rank=(foundation/'warning_rank.lsrk').read_text().split('// Four stable passes')[0]
    (work/'rank.lsrk').write_text(header[header.index('from "text'):]+rank)
    src=(rust/'contract/cli/src/edits.rs').read_text()
    (work/'diff.rs').write_text(src[src.index('fn minimal_diff_range'):src.index('/// Multi-file check entrypoint')])
    # Keep the private warning merge, sort, typed hole selection and
    # missing-use queue consumption exactly as in the pinned compiler.
    def part(a,b):
        return src[src.index(a):src.index(b,src.index(a))]
    (work/'selection.rs').write_text('''fn select(mut warnings:Vec<CompileError>,mapped_warnings:Vec<CompileError>,mapped:bool)->Vec<CompileError>{
        if mapped {
    '''+part('            warnings.retain','        }\n    }\n    warnings.sort')+'''
        }
    '''+part('    warnings.sort','    // Harvest')+'''warnings
    }
    fn lookup(err:&CompileError,checked:&Checked,mut use_fixes_by_file:&mut BTreeMap<String,Vec<u32>>,fdisp:String)->(Option<u32>,Vec<u32>){
    '''+part('        let hole = if err.id == "type-hole"', '        if fixes.is_empty() && !ftext')+'''
        (hole,fixes)
    }''')
    (work/'titles.rs').write_text('fn title(lines:&[Line])->String {\n'+part('    let title = if lines.len()', '    Some(single_edit_fix(')+'title\n}')

def tests(answers,lit):
    import json,struct
    def words(v):
        return lit(struct.pack('<'+'I'*len(v),*v))
    tests=['''from "report.lsrk" import cli_report_request, cli_report, cli_use_edit
fn decode(src: Slice[u8], edit dst: Slice[u32]) -> unit:
  for i in 0..<src.len/4:
    let j=i*4
    dst[i]=as_u32(src[j])+as_u32(src[j+1])*256+as_u32(src[j+2])*65536+as_u32(src[j+3])*16777216
fn compare(buf,r,h: Slice[u8], u,e,w: u32, mapped: bool, expected: Slice[u8]) -> bool:
  var rows: FixedArray[u32,200]=fixed_new()
  var holes: FixedArray[u32,16]=fixed_new()
  var want: FixedArray[u32,160]=fixed_new()
  var dst: FixedArray[u32,160]=fixed_new()
  decode(src: r,edit dst: rows.as_mut_slice())
  decode(src: h,edit dst: holes.as_mut_slice())
  decode(src: expected,edit dst: want.as_mut_slice())
  let n=cli_report(buf:,rows: rows.as_slice().take(r.len/4),holes: holes.as_slice().take(h.len/4),uses: u,errors: e,warnings: w,mapped:,edit dst: dst.as_mut_slice())
  if n!=as_i64(expected.len/32): return false
  for i in 0..<expected.len/4:
    if dst[i]!=want[i]: return false
  return true
pub fn test_cli_requests() -> bool:
  if cli_report_request(ok: true,id: b"lower-termination-bound",line: 1)!=1: return false
  if cli_report_request(ok: true,id: b"lower-termination-bound",line: 2)!=0: return false
  if cli_report_request(ok: false,id: b"lower-termination-bound",line: 0)!=0: return false
  if cli_report_request(ok: true,id: b"contract-use-missing",line: 0)!=0: return false
  if cli_report_request(ok: false,id: b"contract-use-missing",line: 3)!=2: return false
  return cli_report_request(ok: false,id: b"other",line: 0)==0''']
    for i,(kind,data) in enumerate(answers('report',('contract_syntax','serde_json'))):
        tests.append(f'pub fn test_cli_report_{i}() -> bool:')
        if kind=='R':
            buf,rows,holes,u,e,w,m,expected=json.loads(data)
            tests.append(f'  return compare(buf: {lit(buf.encode())},r: {words(rows)},h: {words(holes)},u: {u},e: {e},w: {w},mapped: {str(m).lower()},expected: {words(expected)})')
        else:
            a,b,n,label,start,end,last=json.loads(data)
            tests+=['  var span: FixedArray[u32,3]=fixed_new()', '  var title: FixedArray[u8,64]=fixed_new()']
            size=len(label.encode())
            call=f'cli_use_edit(old: {lit(a.encode())},updated: {lit(b.encode())},first: {lit("use π".encode())},count: {n},edit span: span.as_mut_slice(),edit title: title.as_mut_slice())'
            tests.append(f'  if {call}!={size}: return false')
            if size:
                tests.append(f'  if span[0]!={start} or span[1]!={end} or span[2]!={last}: return false')
                tests.append(f'  if not title.as_slice().eq_at(0,{lit(label.encode())}): return false')
                tests.append('  if '+call.replace('title.as_mut_slice()',f'title.as_mut_slice().take_mut({size-1})')+'!=-1: return false')
            tests.append('  return true')
    tests+=['pub fn test_cli_report_guards() -> bool:', '  var data: FixedArray[u32,10]=fixed_new()', '  var dst: FixedArray[u32,8]=fixed_new()', '  var title: FixedArray[u8,8]=fixed_new()']
    for errors,warnings,size,status in [(0,0,8,1),(1,0,8,-2),(0,1,8,-2),(0,0,7,-1)]:
        tests.append(f'  if cli_report(buf: b"",rows: data.as_slice(),holes: data.as_slice().take(0),uses: 0,errors: {errors},warnings: {warnings},mapped: false,edit dst: dst.as_mut_slice().take_mut({size}))!={status}: return false')
    for old,new,size,status in [(b'a',b'b',0,-1),(b'a',b'b',7,-1),(b'a',b'\xff',8,-2),(b'\xff',b'a',8,-2)]:
        tests.append(f'  if cli_use_edit(old: {lit(old)},updated: {lit(new)},first: b"",count: 2,edit span: dst.as_mut_slice(),edit title: title.as_mut_slice().take_mut({size}))!={status}: return false')
    tests+=['  return true']
    return tests

def generated(count=1000000):
    from group_runner import run,rustc,evidence
    rustc('report','report_generated','--cfg','generated','-L','native=.','--extern','cli_k=libcli_k.rlib',deps=('contract_syntax','serde_json'))
    result=run(2,'report_generated',['./report_generated',str(count)])
    assert result.strip()==f'report={count} diff={count}'
    evidence['rungs']['2'][-1]['comparisons']=dict(report=count,diff=count)
