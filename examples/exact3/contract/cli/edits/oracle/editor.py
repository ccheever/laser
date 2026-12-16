def prepare(repo,work,rust):
    import re
    # Keep the tag recognizer's private copy of the base library local.
    # Imported helpers otherwise export a second BaseJsonStep layout.
    tags=(work/'tags.lsrk').read_text()
    tags=re.sub(r'\b(base_|Base|Cs)(?=\w+)',lambda m:'Edit'+m[0] if m[0]!='base_' else 'cli_editor_base_',tags)
    (work/'editor_tags.lsrk').write_text(tags)
    (work/'editor_styles.lsrk').write_text((work/'styles.lsrk').read_text().replace('"tags.lsrk"','"editor_tags.lsrk"'))
    cli=rust/'contract/cli'
    # Feed the private visitor the same File, including synthetic float
    # payloads outside the grammar, without modifying the visitor.
    code=(cli/'src/migrate_styles.rs').read_text()
    imports=code[code.index('use contract_syntax'):code.index('/// Migrate retired syntax')]
    visitor=code[code.index('    for style in &file.styles'):code.index('    contract_syntax::parse(&out)?;')]
    (work/'original_editor.rs').write_text(imports+'''
mod css { include!("original_css.rs"); }
fn original(migrated:&str,file:&File)->Result<Option<String>,SyntaxError>{
'''+visitor+'    Ok(Some(out))\n}\n'+code[code.index('fn manual('):])
    adapter=(repo/'oracle/adapter/inline.rs').read_text()
    (work/'loan.rs').write_text(adapter.split('fn inline(')[0])
    (work/'inline_bytes.rs').write_text(adapter[adapter.index('fn inline_bytes('):])
    cases=(cli/'tests/it/migrate.rs').read_text()
    rows=[]
    for test in ('migrate_scoped_properties','property_aliases','scoped_properties_keep_source'):
        part=cases.split('fn '+test,1)[1].split('#[test]',1)[0]
        rows+=re.findall(r'let (?:before|multiline) = (r##".*?"##|"(?:\\.|[^"\\])*");',part,re.S)
    assert len(rows)==4
    cases=cases.split('fn migration_refuses_properties',1)[1]
    refused=cases[cases.index('    for (decl,'):cases.index('        let errors =')]
    (work/'editor_inputs.rs').write_text('fn inputs()->Vec<String>{\nlet mut cases=vec!['+','.join(s+'.to_owned()' for s in rows)+'];\n'+refused+'let _=why; cases.push(source);\n}\ncases\n}\n')

def tests(answers,lit):
    import json
    out=['''from "editor.lsrk" import cli_edits_inline, cli_editor_checked, cli_editor_remap
fn replay(src,buf: Slice[u8],rows: Slice[u32],status,line,col,end: u32,expected: Slice[u8],cap: u32) -> bool:
  var meta: FixedArray[u32,4]=fixed_new()
  var table: FixedArray[u8,1024]=fixed_new()
  var tmp: FixedArray[u8,512]=fixed_new()
  var rep: FixedArray[u8,512]=fixed_new()
  var dst: FixedArray[u8,512]=fixed_new()
  var values: FixedArray[u32,256]=fixed_new()
  var reads: FixedArray[u32,256]=fixed_new()
  var deps: FixedArray[u32,256]=fixed_new()
  var stack: FixedArray[u32,512]=fixed_new()
  var sorted: FixedArray[u32,32]=fixed_new()
  var left: FixedArray[u32,32]=fixed_new()
  var ready: FixedArray[u32,32]=fixed_new()
  var order: FixedArray[u32,32]=fixed_new()
  var table_size: u32=1024
  var tmp_size: u32=512
  var order_size: u32=32
  var meta_size: u32=4
  var deps_size: u32=256
  if status==8: deps_size=8
  if status==4: table_size=11
  if status==5: tmp_size=1
  if status==6: order_size=0
  if status==7: meta_size=3
  let n=cli_edits_inline(src:,buf:,rows:,edit meta: meta.as_mut_slice().take_mut(meta_size),edit table: table.as_mut_slice().take_mut(table_size),edit tmp: tmp.as_mut_slice().take_mut(tmp_size),edit replacements: rep.as_mut_slice(),edit dst: dst.as_mut_slice().take_mut(cap),edit values: values.as_mut_slice(),edit reads: reads.as_mut_slice(),edit deps: deps.as_mut_slice().take_mut(deps_size),edit stack: stack.as_mut_slice(),edit sorted: sorted.as_mut_slice(),edit left: left.as_mut_slice(),edit ready: ready.as_mut_slice(),edit order: order.as_mut_slice().take_mut(order_size))
  if status>3: return n== -1
  if status==3: return n== -2
  if cap<expected.len: return n== -1
  if n!=as_i64(expected.len) or meta[0]!=status: return false
  if status==2 and (meta[1]!=line or meta[2]!=col or meta[3]!=end): return false
  return dst.as_slice().eq_at(0,expected)''']
    for i,(raw,) in enumerate(answers('editor',('contract_syntax','contract_lower','serde_json','cssparser'))):
        src,buf,rows,(status,line,col,end),expected=json.loads(raw)
        out.extend([f'pub fn test_cli_editor_{i}() -> bool:',f'  var rows: FixedArray[u32,{len(rows)}]=fixed_new()'])
        out.extend(f'  rows[{j}]={x}' for j,x in enumerate(rows) if x)
        call=f'replay(src: {lit(src.encode())},buf: {lit(bytes(buf))},rows: rows.as_slice(),status: {status},line: {line},col: {col},end: {end},expected: {lit(expected.encode())},cap: '
        size=len(expected.encode())
        def guard(tag):
            return '  if not '+call.replace(f'status: {status},',f'status: {tag},')+'512): return false'
        if '--x="var(--y)" --y="blue"' in src:
            out.extend([guard(4),guard(6),guard(7),guard(8)])
            for at,bad in [(6,len(rows)//9+1),(9+3,0),(9+4,0),(9+7,99)]:
                out.extend([f'  rows[{at}]={bad}',guard(3),f'  rows[{at}]={rows[at]}'])
        if '--x="var(--y)" --y="var(--x)"' in src:
            out.append(guard(8))
        if '--x="var(--y)"' in src and '--y=' not in src:
            out.append(guard(4))
        if '--ink=value' in src: out.append(guard(5))
        if size: out.append(f'  if not {call}{size-1}): return false')
        out.append(f'  return {call}{size})')
    out.append('''pub fn test_cli_typed_copies() -> bool:
  var state: FixedArray[u32,2]=fixed_new()
  var stack: FixedArray[u32,32]=fixed_new()
  var edits: FixedArray[u32,8]=fixed_new()
  var order: FixedArray[u32,2]=fixed_new()
  var bytes: FixedArray[u8,64]=fixed_new()
  var dst: FixedArray[u8,64]=fixed_new()
  var errors: FixedArray[u32,12]=fixed_new()
  errors[1]=20
  errors[6]=20
  errors[7]=23
  errors[9]=1
  errors[10]=1
  errors[11]=2
  if cli_editor_remap(source: b"xy",migrated: b"xy"): return false
  if not cli_editor_remap(source: b"xy",migrated: b"xz"): return false''')
    missing='type-strings-missing'
    copy='type-legacy-record-copy'
    assert len(missing)==20 and len(copy)==23
    call='cli_editor_checked(src: b"R(a, y=2,)",ids: b"'+missing+copy+'",errors: errors.as_slice(),edit state: state.as_mut_slice(),edit stack: stack.as_mut_slice(),edit edits: edits.as_mut_slice(),edit order: order.as_mut_slice(),edit bytes: bytes.as_mut_slice(),edit dst: dst.as_mut_slice())'
    out.extend([f'  if {call}!=0 or state[0]!=1 or state[1]!=5: return false',
                '  errors[8]=1',
                f'  if {call}!=10 or state[1]!=0: return false',
                '  errors[8]=0',
                '  if '+call.replace('bytes.as_mut_slice()','bytes.as_mut_slice().take_mut(1)')+'!=-1: return false',
                '  if '+call.replace('edits.as_mut_slice()','edits.as_mut_slice().take_mut(3)')+'!=-1: return false',
                '  if '+call.replace('dst.as_mut_slice()','dst.as_mut_slice().take_mut(4)')+'!=-1: return false',
                f'  if {call}!=16 or state[1]!=3 or not dst.as_slice().eq_at(0,b"a with {{ y: 2, }}"): return false',
                '  state[0]=0',
                '  errors[1]=0',
                f'  if {call}!=16 or state[1]!=3: return false',
                '  errors[11]=1',
                f'  if {call}!=10 or state[1]!=0: return false',
                '  errors[7]=24',
                f'  if {call}!=-2: return false',
                '  return true'])
    return out

def generated(count=1000000):
    from group_runner import run,rustc,evidence
    rustc('editor','editor_generated','--cfg','generated','-L','native=.','--extern','cli_k=libcli_k.rlib',deps=('contract_syntax','contract_lower','serde_json','cssparser'))
    result=run(2,'editor_generated',['./editor_generated',str(count)])
    assert result.strip()==f'editor={count} numbers={count}'
    evidence['rungs']['2'][-1]['comparisons']=dict(editor=count,numbers=count)
    from group_runner import oracle,work
    from shutil import copyfile
    copyfile(oracle/'session_generated.rs',work/'session_generated.rs')
    rustc('session_generated','session_generated','-L','native=.','--extern','cli_k=libcli_k.rlib',deps=('contract_syntax',))
    result=run(2,'session_generated',['./session_generated',str(count)])
    assert result.strip()==f'checked={count}'
    evidence['rungs']['2'][-1]['comparisons']=dict(checked=count)
