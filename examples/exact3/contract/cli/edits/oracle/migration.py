import json

def prepare(rust,work):
    original=(rust/'contract/cli/src/migrate_styles.rs').read_text()
    manual=original[original.index('fn manual('):original.index('fn property_name(')]
    editor=original[original.index('struct Editor'):original.index('    fn node(')]
    (work/'remove.rs').write_text(manual+editor+'}\nmod css { include!("original_css.rs"); }\n')

def tests(answers,lit):
    result=['from "styles.lsrk" import cli_migrate_source, cli_edits_remove, cli_edits_attr, cli_edits_migration_error, cli_crate_compile_session_migrate_path_source']
    for i,(row,) in enumerate(answers('styles',('contract_syntax','contract_lower','serde_json','cssparser'))):
        kind,s,*args=json.loads(row)
        text=lit(s.encode())
        result.append(f'pub fn test_cli_styles_{i}() -> bool:')
        if kind=='attr':
            result.append(f'  return cli_edits_attr({text})=={args[0]}')
        elif kind=='scan':
            result+=['  var stack: FixedArray[u32,64]=fixed_new()',f'  if cli_migrate_source(src: {text}, edit stack: stack.as_mut_slice())!={int(args[0])}: return false',
                f'  return cli_crate_compile_session_migrate_path_source(stage: 0, src: {text}, ok: true, outside: false, missing: false, tried: false, changes: 0)=={int(args[1])}']
        else:
            a,b,after,start,end=args
            assert s[:start]+s[end:]==after
            result+=['  var stack: FixedArray[u32,64]=fixed_new()', '  var pair: FixedArray[u32,2]=fixed_new()',
                f'  if cli_edits_remove(src: {text}, start: {a}, end: {b}, edit stack: stack.as_mut_slice(), edit pair: pair.as_mut_slice())!=0: return false',
                f'  return pair[0]=={start} and pair[1]=={end}']
    result.append('pub fn test_cli_styles_calls() -> bool:')
    for op,ok,outside,missing,tried,n,want in [
        (1,0,0,0,0,0,0),(1,1,0,0,0,0,3),(1,1,1,0,0,0,2),(2,1,0,0,0,0,3),
        (3,0,0,0,0,0,0),(3,1,0,0,0,0,4),(4,1,0,0,0,0,0),(4,0,0,0,0,0,6),
        (4,0,0,1,0,0,5),(4,0,0,1,1,0,6),(5,0,0,0,1,0,6),(5,1,0,0,1,0,3),
        (6,1,0,0,0,0,7),(7,1,0,0,0,0,0),(7,1,0,0,0,1,3),(8,1,0,0,0,0,-2)]:
        vals=[str(bool(x)).lower() for x in (ok,outside,missing,tried)]
        result.append(f'  if cli_crate_compile_session_migrate_path_source(stage: {op}, src: b"", ok: {vals[0]}, outside: {vals[1]}, missing: {vals[2]}, tried: {vals[3]}, changes: {n})!={want}: return false')
    result.append('''  if cli_edits_migration_error(id: b"type-strings-missing", source: 1)!=1: return false
  if cli_edits_migration_error(id: b"type-legacy-record-copy", source: 0)!=2: return false
  if cli_edits_migration_error(id: b"type-legacy-record-copy", source: 1)!=0: return false
  if cli_edits_migration_error(id: b"other", source: 0)!=0: return false
  if cli_edits_migration_error(id: b"\\xff", source: 0)!=-2: return false
  if cli_edits_attr(b"\\xff")!=-2: return false
  return true
pub fn test_cli_styles_ranges() -> bool:
  var stack: FixedArray[u32,2]=fixed_new()
  var pair: FixedArray[u32,2]=fixed_new()
  var short: FixedArray[u32,1]=fixed_new()
  if cli_crate_compile_session_migrate_path_source(stage: 0, src: b"\\xff", ok: true, outside: false, missing: false, tried: false, changes: 0)!=-2: return false
  if cli_migrate_source(src: b"\\x60$\\x7b--", edit stack: short.as_mut_slice())!=-1: return false
  if cli_migrate_source(src: b"\\xff", edit stack: stack.as_mut_slice())!=-2: return false
  if cli_edits_remove(src: b"//", start: 0, end: 2, edit stack: stack.as_mut_slice(), edit pair: pair.as_mut_slice())!=1: return false
  if cli_edits_remove(src: b"x", start: 1, end: 0, edit stack: stack.as_mut_slice(), edit pair: pair.as_mut_slice())!=-2: return false
  if cli_edits_remove(src: b"x", start: 0, end: 2, edit stack: stack.as_mut_slice(), edit pair: pair.as_mut_slice())!=-2: return false
  if cli_edits_remove(src: b"x", start: 0, end: 1, edit stack: stack.as_mut_slice(), edit pair: short.as_mut_slice())!=-1: return false
  if cli_edits_remove(src: b"\\xff", start: 0, end: 1, edit stack: stack.as_mut_slice(), edit pair: pair.as_mut_slice())!=-2: return false
  if cli_edits_remove(src: b"\\tx\\t\\r", start: 1, end: 2, edit stack: stack.as_mut_slice(), edit pair: pair.as_mut_slice())!=0: return false
  return pair[0]==0 and pair[1]==4''')
    return result

def prepare_order(rust,work):
    text=(rust/'contract/cli/src/migrate_styles.rs').read_text()
    helpers=text[text.index('fn manual('):text.index('struct Editor')]
    define=text[text.index("fn define<'a>"):]
    define=define.replace('remaining: &mut usize,','remaining: &mut usize, trace: &mut Vec<u32>,')
    site='let (span, text, _) = pending.remove(name).unwrap();'
    assert define.count(site)==1
    (work/'define.rs').write_text(helpers+define.replace(site,site+' trace.push(span.line-1);'))

def order(answers,lit):
    tests=['from "order.lsrk" import cli_edits_order']
    for i,(row,) in enumerate(answers('order',('contract_syntax','cssparser','serde_json'))):
        nodes,ready,cycle=json.loads(row)
        n=len(nodes)
        buf=b''
        rows=[0]*4*n
        for j,(name,deps) in enumerate(nodes):
            name=name.encode()
            rows[4*j:4*j+4]=[len(buf),len(name),len(rows),len(deps)]
            buf+=name
            for read in deps:
                read=read.encode()
                rows+=[len(buf),len(read)]
                buf+=read
        tests.append(f'pub fn test_cli_order_{i}() -> bool:')
        tests.extend(f'  var {key}: FixedArray[u32,{max(1,n)}]=fixed_new()' for key in ('sorted','left','ready','order','cycle'))
        tests.append(f'  var rows: FixedArray[u32,{max(1,len(rows))}]=fixed_new()')
        tests.extend(f'  rows[{p}]={x}' for p,x in enumerate(rows) if x)
        tests.append(f'  let n=cli_edits_order(buf: {lit(buf)}, rows: rows.as_slice().take({len(rows)}), count: {n}, edit sorted: sorted.as_mut_slice(), edit left: left.as_mut_slice(), edit ready: ready.as_mut_slice(), edit order: order.as_mut_slice(), edit cycle: cycle.as_mut_slice())')
        tests.extend(f'  if order[{p}]!={x}: return false' for p,x in enumerate(ready))
        tests.append(f'  return n=={len(ready)} and cycle[0]=={cycle}')
    for i,(length,count,words,buf,want) in enumerate([
        (3,1,[],b'',-2),(5,1,[],b'',-2),(8,2,[],b'',-1),(4,1,[0,0,5,0],b'',-2),
        (4,1,[0,0,4,1],b'',-2),(4,1,[1],b'',-2),(4,1,[0,1],b'',-2),
        (4,1,[0,1],b'\xff',-2),(6,1,[0,1,4,1,0,2],b'a',-2)]):
        tests.append(f'pub fn test_cli_order_bad_{i}() -> bool:')
        tests.extend(f'  var {key}: FixedArray[u32,1]=fixed_new()' for key in ('sorted','left','ready','order','cycle'))
        tests.append(f'  var rows: FixedArray[u32,{length}]=fixed_new()')
        tests.extend(f'  rows[{p}]={x}' for p,x in enumerate(words))
        tests.append(f'  return cli_edits_order(buf: {lit(buf)}, rows: rows.as_slice(), count: {count}, edit sorted: sorted.as_mut_slice(), edit left: left.as_mut_slice(), edit ready: ready.as_mut_slice(), edit order: order.as_mut_slice(), edit cycle: cycle.as_mut_slice())=={want}')
    for key in ('sorted','left','ready','order','cycle'):
        args=', '.join(f'edit {k}: {k}.as_mut_slice()'+('.take_mut(0)' if k==key else '') for k in ('sorted','left','ready','order','cycle'))
        tests.append(f'pub fn test_cli_order_short_{key}() -> bool:')
        tests.extend(f'  var {k}: FixedArray[u32,1]=fixed_new()' for k in ('sorted','left','ready','order','cycle'))
        tests.append('  var rows: FixedArray[u32,4]=fixed_new()')
        tests.append(f'  return cli_edits_order(buf: b"", rows: rows.as_slice(), count: 1, {args})==-1')
    return tests
