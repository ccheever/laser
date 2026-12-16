"""Generate only data and test calls. Everything under test is committed K."""
from pathlib import Path


def lit(data):
    return 'b"' + ''.join(chr(x) if 32 <= x < 127 and x not in (34, 92)
                          else '\\x%02x' % x for x in data) + '"'


def properties(row):
    data, spans = b'', []
    for text in row['fields']:
        if text is None:
            spans.extend([4294967295, 0])
        else:
            start = len(data)
            data += text.encode()
            spans.extend([start,len(data)])
    return data, spans


def fixture(work, rows):
    src = [Path('fixture.lsrk').read_text(),Path('oracle/fixture_tests.lsrk').read_text()]
    for i,row in enumerate(rows):
        op = row['op']
        if op not in ('text_of','view_id','query'):
            continue
        src.append(f'pub fn test_cli_vnext_cases_{op}_{i}() -> bool:')
        if op != 'query':
            if op == 'text_of':
                data, ids = properties(row)
            else:
                ids = row['ids']
            src.append(f'  var ids: FixedArray[u32, {len(ids)}]=fixed_new()')
            src.extend(f'  ids[{j}]={x}' for j,x in enumerate(ids))
        if op == 'view_id':
            src.append(f"  return cli_vnext_view_id(ids.as_slice())=={row['answer']}")
            continue
        expected = row['answer'].encode()
        src.append(f'  var dst: FixedArray[u8, {max(1,len(expected))}]=fixed_new()')
        if op == 'text_of':
            call = f'cli_vnext_text(data: {lit(data)}, ranges: ids.as_slice(), edit dst: dst.as_mut_slice())'
        else:
            call = f'cli_vnext_unavailable(source: {lit(row["name"].encode())}, edit dst: dst.as_mut_slice())'
        src.extend([f'  if {call}!={len(expected)}: return false',
                    f'  return dst.as_slice().eq_at(0,{lit(expected)})'])
    (work/'fixture.lsrk').write_text('\n'.join(src)+'\n')


def repairs(work, rows):
    src = [Path('repairs.lsrk').read_text(), Path('oracle/repair_tests.lsrk').read_text()]
    for i,row in enumerate(rows):
        if row['op'] != 'machine_pass':
            continue
        answer = row['answer']
        source, after = row['src'].encode(), answer['after'].encode()
        table, text = [], b''
        for diag in answer['before']['diagnostics']:
            for fix in diag.get('fixes',[]):
                tag = ['machine-applicable','possibly-wrong','none'].index(fix['applicability'])
                for file in fix['action']['files']:
                    assert file['revision'] == answer['revision']
                    for rep in file['replacements']:
                        start = len(text)
                        text += rep['text'].encode()
                        table.extend([tag, rep['start'], rep['end'], start, len(text)])
        src.extend([f'pub fn test_cli_vnext_cases_pass_{i}() -> bool:',
                    f'  var rows: FixedArray[u32, {max(1,len(table))}]=fixed_new()',
                    f'  var dst: FixedArray[u8, {len(after)}]=fixed_new()'])
        src.extend(f'  rows[{j}]={v}' for j,v in enumerate(table))
        src.append(f'  let data={lit(source)}')
        src.append(f'  let rev={lit(answer["revision"].encode())}')
        args = f'source: data,revision: rev,text: {lit(text)},rows: rows.as_slice().take({len(table)}),edit dst: dst.as_mut_slice()'
        src.extend([f'  let result=cli_vnext_apply({args})',
                    f'  if result!={(answer["applied"]<<32)+len(after)}: return false',
                    f'  if not dst.as_slice().eq_at(0,{lit(after)}): return false',
                    f'  return cli_vnext_apply({args}.take_mut({len(after)-1}))== -1'])
    (work/'repairs.lsrk').write_text('\n'.join(src)+'\n')
